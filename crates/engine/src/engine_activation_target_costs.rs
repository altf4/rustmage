//! Target-dependent activation totals lock after targeting, before mana/payment.
use super::*;

/// A fixed activation has one actor, one source and one set of live
/// discounts. Scan its eligible recipients before checking a payment.
struct TargetPrices<'g> {
    game: &'g Game,
    query: characteristic_query::CharacteristicQuery<'g>,
    actor: Player,
    source: ObjectRef,
    definition: Card,
    ability: u16,
    equipment: Option<Player>,
    counters: live_counters::Index<'g>,
}

impl<'g> TargetPrices<'g> {
    fn new(
        game: &'g Game,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        ability: u16,
    ) -> Self {
        Self {
            game,
            query: game.characteristic_query(),
            actor,
            source,
            definition,
            ability,
            equipment: game.equipment_activation_controller(source),
            counters: live_counters::Index::new(
                &game.state.named_counters,
                game.state.objects.len(),
            ),
        }
    }

    fn discount(&self, target: Target) -> u64 {
        let Self {
            actor,
            source,
            definition,
            ability,
            ..
        } = *self;
        let mut reduction = definition
            .activation_target_reduction(ability)
            .filter(|rule| {
                self.game
                    .activation_target_matches(rule.rule, actor, source, target)
            })
            .map_or(0, |r| u64::from(r.generic));
        if let Target::Card(id) = target
            && self.game.on_battlefield(id)
        {
            if let Some(kind) = definition.activation_target_counter_discount(ability) {
                let object = &self.game.state.objects[id as usize];
                reduction = reduction.saturating_add(
                    self.counters
                        .amounts(self.game.object_ref(id), object.counters)
                        .get(kind),
                );
            }
            let factor = definition.activation_target_color_discount(ability);
            if factor != 0 {
                let colors = ability_world::CharacteristicWorld::colors(&self.query, id);
                reduction = reduction
                    .saturating_add(u64::from(factor) * u64::from((colors & 31).count_ones()));
            }
            if let Some(controller) = self.equipment {
                reduction = reduction.saturating_add(
                    self.query
                        .equipment_target_reduction_for_controller(controller, id),
                );
            }
        }
        reduction.saturating_add(u64::from(
            self.query
                .equip_target_reduction(actor, definition, ability, target),
        ))
    }

    /// Target discounts affect only the generic part of a fixed total.
    /// A payment for a larger generic amount covers the smaller one by
    /// leaving mana unspent. An additional exile cost can also depend on
    /// mana value. In that case check the two extrema only, even if an
    /// intermediate compromise could work after manual preparation.
    fn fund_best_target(
        &self,
        item: Option<&SpellView>,
        rule: TargetRule,
        mut fund: impl FnMut(Target) -> bool,
    ) -> bool {
        let uses_value = self
            .definition
            .activation(self.ability)
            .cost
            .additional
            .is_some_and(|c| c.kind.uses_target_mana_value());
        let mut cheapest = None;
        let mut least_value = None;
        let mut consider = |target| {
            let discount = self.discount(target);
            if cheapest.is_none_or(|(d, _)| discount > d) {
                cheapest = Some((discount, target));
            }
            if uses_value && let Target::Card(id) = target {
                let value = self.game.object_mana_value(id);
                if least_value.is_none_or(|(v, _)| value < v) {
                    least_value = Some((value, target));
                }
            }
            false
        };
        if let Some(item) = item {
            self.game.visit_item_targets(item, rule, &mut consider);
        } else {
            self.game
                .visit_targets(rule, self.actor, self.source, &mut consider);
        }
        let Some((_, first)) = cheapest else {
            return false;
        };
        fund(first) || least_value.is_some_and(|(_, t)| t != first && fund(t))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn item_activation_generic_increase(&self, item: &SpellView, mana: bool) -> u32 {
        self.activation_increase_for_targets(item, mana, None)
    }

    fn activation_increase_for_targets(
        &self,
        item: &SpellView,
        mana: bool,
        extra: Option<Target>,
    ) -> u32 {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return 0;
        };
        let source = item.source.or_rollback("activation source");
        let base = ability_world::CharacteristicWorld::activation_generic_increase_for(
            self,
            item.controller,
            source.id,
            mana,
            source.card.activation(ability).cost.loyalty.is_some(),
        );
        if mana || item.is_copy {
            return base;
        }
        let tax = self.opposing_subtype_target_tax(item.controller, &item.targets, extra);
        base.saturating_add(u32::try_from(tax).unwrap_or(u32::MAX))
    }

    fn equip_hand_life_cost(&self, a: &Announcement) -> u32 {
        if !a.activation_cost_route.replaces_printed_cost() && a.equip_pays_life_for_hand() {
            u32::try_from(self.hand_count(a.item.controller)).capacity("equip life cost exhausted")
        } else {
            0
        }
    }
    /// CR602.2b/601.2f: determine increases before reductions after the last
    /// target/X choice. Nothing in the subsequent payment window resamples it.
    pub(super) fn freeze_activation_total(&mut self) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return false;
        };
        if !a.pay_window || a.total_cost.is_some() {
            return false;
        }
        let life = self.equip_hand_life_cost(a);
        if life != 0 {
            let a = self.state.active_announcement_mut();
            a.add_origin_life_cost(life);
            a.initialize_cast_costs(false);
        }
        let a = self.state.active_announcement();
        if a.additional_cost()
            .is_some_and(|c| c.kind.uses_target_mana_value())
        {
            let Target::Card(target) = a.item.targets[0].target else {
                unreachable!("mana-value exile cost has one card target");
            };
            let minimum = self.object_mana_value(target);
            self.state
                .active_announcement_mut()
                .cast_costs
                .as_mut()
                .or_rollback("ordered mana-value exile cost")
                .target_mana_value = Some(minimum);
        }
        let a = self.state.active_announcement();
        let source = a.item.source.or_rollback("activation source");
        let increase = self.item_activation_generic_increase(&a.item, false);
        let discount = self.item_activation_discount(&a.item);
        let target_discount = if source.card.activation_target_color_discount(ability) != 0 {
            let target = a
                .item
                .targets
                .first()
                .or_rollback("one mandatory color target")
                .target;
            self.activation_target_discount(
                a.item.controller,
                source.object,
                source.card,
                ability,
                target,
            )
        } else {
            self.selected_activation_target_discount(&a.item)
        };
        let [minimum, alternate] = a.activation_totals(
            a.raw_activation_choice(),
            discount.with_ordinary(target_discount),
            increase,
        );
        let mut total = minimum.or_rollback("validated activation total");
        let order_costs = alternate.and_then(|alternate| {
            let mut candidate = a.clone();
            candidate.generic_cost_increase = increase;
            candidate.total_cost = Some(alternate);
            if !self.activation_total_fundable(&candidate) {
                return None;
            }
            candidate.total_cost = Some(total);
            if self.activation_total_fundable(&candidate) {
                Some([total, alternate])
            } else {
                total = alternate;
                None
            }
        });
        let a = self.state.active_announcement_mut();
        a.generic_cost_increase = increase;
        a.activation_discount = u32::try_from(discount.ordinary).unwrap_or(u32::MAX);
        if let Some(totals) = order_costs {
            a.activation_reductions
                .get_or_insert_with(Box::default)
                .order_costs = Some(totals);
            self.state.pending = Pending::ActivationCost {
                player: a.item.controller,
            };
            true
        } else {
            a.total_cost = Some(total);
            false
        }
    }

    pub(super) fn activation_target_totals(
        &self,
        a: &Announcement,
        target: Target,
    ) -> [Option<ManaCost>; 2] {
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            unreachable!()
        };
        let source = a.item.source.or_rollback("activation source");
        let discount =
            self.item_activation_discount(&a.item)
                .with_ordinary(self.activation_target_discount(
                    a.item.controller,
                    source.object,
                    source.card,
                    ability,
                    target,
                ));
        a.activation_totals(
            a.raw_activation_choice(),
            discount,
            self.activation_increase_for_targets(&a.item, false, Some(target)),
        )
    }

    fn activation_target_discount(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        ability: u16,
        target: Target,
    ) -> u64 {
        TargetPrices::new(self, actor, source, definition, ability).discount(target)
    }

    fn activation_target_total(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        ability: u16,
        target: Target,
        mut base: ManaCost,
    ) -> ManaCost {
        let discount = self.activation_target_discount(actor, source, definition, ability, target);
        base.generic = u32::try_from(u64::from(base.generic).saturating_sub(discount))
            .capacity("a target discount cannot increase the cost");
        base
    }

    fn selected_activation_target_discount(&self, item: &SpellView) -> u64 {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            unreachable!("activation target discount");
        };
        let source = item.source.or_rollback("activation source");
        let matching_target = source
            .card
            .activation_target_reduction(ability)
            .filter(|rule| {
                item.targets.iter().any(|b| {
                    self.same_target_object(*b)
                        && self.item_target_matches(item, rule.rule, b.target)
                })
            });
        let mut discount = matching_target.map_or(0, |rule| u64::from(rule.generic));
        let prices = TargetPrices::new(self, item.controller, source.object, source.card, ability);
        let mut counted = linear::IdSet::default();
        for target in &item.targets {
            if !self.same_target_object(*target) {
                continue;
            }
            if let Target::Card(id) = target.target {
                if let Some(controller) = prices.equipment
                    && counted.insert(linear::identity(target.object))
                {
                    discount = discount.saturating_add(
                        prices
                            .query
                            .equipment_target_reduction_for_controller(controller, id),
                    );
                }
                if let Some(kind) = source.card.activation_target_counter_discount(ability)
                    && self.on_battlefield(id)
                {
                    discount = discount.saturating_add(
                        prices
                            .counters
                            .amounts(
                                self.object_ref(id),
                                self.state.objects[id as usize].counters,
                            )
                            .get(kind),
                    );
                }
                discount = discount.saturating_add(u64::from(prices.query.equip_target_reduction(
                    item.controller,
                    source.card,
                    ability,
                    target.target,
                )));
            }
        }
        discount
    }
    /// Keep acquired activation identity in the same payment context used by
    /// announcement. A printed slot at the same index has independent history.
    pub(super) fn initial_activation_packet_target_fundable(
        &self,
        packet: &SpellView,
        counter_payment: &Counters,
    ) -> bool {
        let StackKind::ActivatedAbility { ability } = packet.kind else {
            unreachable!("activated packet");
        };
        let Some(source) = packet.source else {
            return false;
        };
        if !self.packet_turn_limit_available(packet, ability, source) {
            return false;
        }
        let mut proposal =
            self.payment_announcement(packet.clone(), counter_payment.clone(), None, None);
        if let Some((kind, base)) = source.card.activation(ability).counter_target_ceiling() {
            let Some(amount) = self.counter_target_minimum(packet, base) else {
                return false;
            };
            if amount > self.counter_count(source.id, kind) {
                return false;
            }
            proposal.counter_payment = Counters::of(kind, amount);
            proposal.item.source_counter_payment = Some(SourceCounterPaymentView {
                kind,
                amount,
                paid: false,
            });
            proposal.plan = self.target_spec(&proposal.item);
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        if let Some(base) = source.card.activation(ability).loyalty_target_value_base() {
            return !self.loyalty_target_amounts(&proposal, base).is_empty();
        }
        if proposal.declares_target_value_x() {
            return !self.target_value_x_intervals(&proposal).is_empty();
        }
        let minimum = source.card.activation(ability).minimum_x();
        if proposal.item.x.is_none() && minimum != 0 {
            proposal.item.x = Some(minimum);
        }
        if self.item_has_equipment_activation_target_discount(packet)
            || self.item_has_activation_subtype_target_tax(packet)
        {
            return self.costed_activation_target_fundable(&proposal, None, false);
        }
        if proposal.has_equip_discard_alternative()
            || proposal.equip_pays_life_for_hand()
            || proposal
                .additional_cost()
                .is_some_and(|c| c.kind.uses_target_mana_value())
            || source.card.activation_target_color_discount(ability) != 0
            || proposal.activation_discounts().leave_one != 0
                && Self::activation_target_sensitive(source.card, ability)
        {
            return self.activation_exact_target_fundable(&proposal, None, false);
        }
        let options = proposal.cost_options().count();
        (0..options).any(|slot| {
            proposal.select_cost(slot);
            if !Self::activation_target_sensitive(source.card, ability) {
                return proposal
                    .untargeted_activation_totals()
                    .into_iter()
                    .flatten()
                    .any(|total| {
                        let mut candidate = proposal.clone();
                        candidate.total_cost = Some(total);
                        self.activation_packet_fundable(&candidate)
                    });
            }
            let spec = proposal
                .plan
                .single()
                .or_rollback("one-target activation cost modifier");
            TargetPrices::new(self, packet.controller, source.object, source.card, ability)
                .fund_best_target(Some(packet), spec.rule, |target| {
                    let mut candidate = proposal.clone();
                    candidate.item.targets.push(self.bind_target(target));
                    candidate.total_cost = Some(self.activation_target_total(
                        packet.controller,
                        source.object,
                        source.card,
                        ability,
                        target,
                        proposal.cost.or_rollback("selected activation cost"),
                    ));
                    self.activation_packet_fundable(&candidate)
                })
        })
    }
    pub(super) fn initial_activation_target_fundable(
        &self,
        goal: FundingGoal,
        plan: TargetPlan,
    ) -> bool {
        let Some((source, index, counters, definition, slot, ..)) = goal.source.as_ref() else {
            unreachable!("activation source");
        };
        if let Some(slot) = slot {
            // Rebuild the same acquired packet used by announcement. Its
            // object pays the costs and its descriptor supplies the words.
            let Some(descriptor) = borrowed_activations::abilities(self, source.card)
                .into_iter()
                .find(|d| {
                    d.source == *source
                        && d.slot == *slot
                        && d.definition == *definition
                        && d.ability == *index
                })
            else {
                return false;
            };
            let packet = self.borrowed_activation_packet(goal.actor, descriptor);
            return self.initial_activation_packet_target_fundable(&packet, counters);
        }
        let ability = definition.activation(*index);
        if ability.loyalty_target_value_base().is_some()
            || ability.counter_target_ceiling().is_some()
            || ability.has_phyrexian_activation_cost()
            || self.active_equipment_activation_target_reduction(*source, ability)
            || self.activation_subtype_target_tax_applies(goal.actor, plan, ability)
        {
            let mut packet = self.activation_packet(goal.actor, source.card, *index);
            packet.set_source_definition(*definition);
            return self.initial_activation_packet_target_fundable(&packet, counters);
        }
        if ability.declares_target_value_x() {
            let mut packet = self.activation_packet(goal.actor, source.card, *index);
            packet.set_source_definition(*definition);
            let proposal = self.payment_announcement(packet, counters.clone(), None, None);
            return !self.target_value_x_intervals(&proposal).is_empty();
        }
        if ability.equip_discard_alternative()
            || ability.equip_pays_life_for_hand()
            || ability
                .cost
                .additional
                .is_some_and(|c| c.kind.uses_target_mana_value())
            || definition.activation_target_color_discount(*index) != 0
            || Self::activation_target_sensitive(*definition, *index)
                && self
                    .activation_generic_discount_for_actor(
                        goal.actor,
                        source.card,
                        *definition,
                        *index,
                    )
                    .leave_one
                    != 0
        {
            let mut packet = self.activation_packet(goal.actor, source.card, *index);
            packet.set_source_definition(*definition);
            let mut proposal = self.payment_announcement(packet, counters.clone(), None, None);
            proposal.plan = plan;
            let minimum = ability.minimum_x();
            if minimum != 0 {
                proposal.item.x = Some(minimum);
            }
            return self.activation_exact_target_fundable(&proposal, None, false);
        }
        if *counters == Counters::default() && self.first_equip_zero_available(goal.actor, ability)
        {
            let mut packet = self.activation_packet(goal.actor, source.card, *index);
            packet.set_source_definition(*definition);
            let announcement = self.payment_announcement(packet, counters.clone(), None, None);
            let purpose = self.purpose_for_item(&announcement.item);
            for (slot, base) in announcement.cost_options().enumerate() {
                if announcement.activation_route_for_index(slot)
                    != ActivationCostRoute::FirstEquipZero
                {
                    continue;
                }
                let fund = |total: ManaCost| {
                    self.can_fund_for(
                        FundingGoal {
                            source: None,
                            reserve: None,
                            actor: goal.actor,
                            required: total.colored,
                            generic: total.generic,
                        },
                        purpose,
                    )
                };
                if !Self::activation_target_sensitive(*definition, *index) {
                    if fund(base) {
                        return true;
                    }
                } else {
                    let Some(spec) = plan.single() else {
                        return false;
                    };
                    if TargetPrices::new(self, goal.actor, *source, *definition, *index)
                        .fund_best_target(None, spec.rule, |target| {
                            fund(self.activation_target_total(
                                goal.actor,
                                *source,
                                *definition,
                                *index,
                                target,
                                base,
                            ))
                        })
                    {
                        return true;
                    }
                }
            }
        }
        // This fast path precedes the announcement. Acquired abilities use
        // their own packet and its donor's words in the full proposal path.
        let additional = ability
            .cost
            .additional
            .map(|cost| self.text_at(*source).activation_additional_cost(cost));
        if !Self::activation_target_sensitive(*definition, *index) {
            return self.activation_can_fund(goal, additional);
        }
        let Some(spec) = plan.single() else {
            return false;
        };
        TargetPrices::new(self, goal.actor, *source, *definition, *index).fund_best_target(
            None,
            spec.rule,
            |target| {
                let total = self.activation_target_total(
                    goal.actor,
                    *source,
                    *definition,
                    *index,
                    target,
                    ManaCost {
                        colored: goal.required,
                        generic: goal.generic,
                    },
                );
                let mut proposal = goal.clone();
                proposal.required = total.colored;
                proposal.generic = total.generic;
                self.activation_can_fund(proposal, additional)
            },
        )
    }
    pub(super) fn announcement_activation_target_fundable(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            unreachable!();
        };
        if self.item_has_equipment_activation_target_discount(&a.item)
            || self.item_has_activation_subtype_target_tax(&a.item)
        {
            return self.costed_activation_target_fundable(a, extra, finished);
        }
        if a.has_equip_discard_alternative()
            || a.equip_pays_life_for_hand()
            || a.additional_cost()
                .is_some_and(|c| c.kind.uses_target_mana_value())
            || match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .activation_target_color_discount(ability)
                != 0
            || a.activation_discounts().leave_one != 0
        {
            return self.activation_exact_target_fundable(a, extra, finished);
        }
        let test = |base: ManaCost| {
            if a.item.borrowed_slot.is_some() && a.additional_cost().is_some() {
                let mut proposal = a.clone();
                proposal.total_cost = Some(base);
                return self.activation_packet_fundable(&proposal);
            }
            let free = a.activation_cost_route == ActivationCostRoute::FirstEquipZero;
            let goal = FundingGoal {
                actor: a.item.controller,
                required: base.colored,
                generic: base.generic,
                reserve: None,
                source: (!free).then(|| {
                    (
                        a.item
                            .source
                            .or_rollback("cost announcement has object source")
                            .object,
                        ability,
                        a.counter_payment.clone(),
                        a.item
                            .source
                            .or_rollback("cost announcement has object source")
                            .card,
                        a.item.borrowed_slot,
                        a.activation_cost_route,
                    )
                }),
            };
            if free {
                self.can_fund_for(goal, self.purpose_for_item(&a.item))
            } else {
                self.activation_can_fund(goal, a.additional_cost())
            }
        };
        if let Some(total) = a.total_cost {
            return test(total);
        }
        let chosen = extra.or_else(|| {
            a.item
                .targets
                .first()
                .filter(|b| self.same_target_object(**b))
                .map(|b| b.target)
        });
        if finished && chosen.is_none() {
            return false;
        }
        let fund_target = |target| {
            let apply = |base| {
                test(
                    self.activation_target_total(
                        a.item.controller,
                        a.item.target_source(),
                        a.item
                            .source
                            .or_rollback("cost announcement has object source")
                            .card,
                        ability,
                        target,
                        base,
                    ),
                )
            };
            if let Some(base) = a.cost {
                apply(base)
            } else {
                a.cost_options().any(apply)
            }
        };
        if let Some(target) = chosen {
            fund_target(target)
        } else {
            let spec = match a.plan.single() {
                Some(value) => value,
                None => return false,
            };
            let Some(source) = a.item.source else {
                return false;
            };
            TargetPrices::new(self, a.item.controller, source.object, source.card, ability)
                .fund_best_target(Some(&a.item), spec.rule, fund_target)
        }
    }

    fn costed_activation_target_fundable(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        if a.total_cost.is_some() {
            return self.activation_packet_fundable(a);
        }
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            return (0..modes.len()).any(|index| {
                if !self.mode_admitted(a, index, false) {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
                proposal.plan = self.target_spec(&proposal.item);
                self.price_costed_activation_mode(&proposal, extra, finished)
            });
        }
        self.price_costed_activation_mode(a, extra, finished)
    }

    fn price_costed_activation_mode(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            unreachable!("equipment activation");
        };
        let Some(source) = a.item.source else {
            return false;
        };
        let base_discounts = self.item_activation_discount(&a.item);
        let fund = |choice: &Announcement| {
            let increase = self.item_activation_generic_increase(&choice.item, false);
            let target_discount = if source.card.activation_target_color_discount(ability) != 0 {
                choice.item.targets.first().map_or(0, |target| {
                    self.activation_target_discount(
                        choice.item.controller,
                        source.object,
                        source.card,
                        ability,
                        target.target,
                    )
                })
            } else {
                self.selected_activation_target_discount(&choice.item)
            };
            choice
                .activation_totals(
                    choice.raw_activation_choice(),
                    base_discounts.with_ordinary(target_discount),
                    increase,
                )
                .into_iter()
                .flatten()
                .any(|total| {
                    let mut selected = choice.clone();
                    selected.generic_cost_increase = increase;
                    selected.total_cost = Some(total);
                    selected.add_origin_life_cost(self.equip_hand_life_cost(choice));
                    if selected
                        .additional_cost()
                        .is_some_and(|c| c.kind.uses_target_mana_value())
                    {
                        let Some(target) = selected
                            .item
                            .targets
                            .first()
                            .and_then(|target| target.object)
                        else {
                            return false;
                        };
                        let minimum = self.object_mana_value(target.card);
                        selected.initialize_cast_costs(false);
                        selected
                            .cast_costs
                            .as_mut()
                            .or_rollback("declared costs")
                            .target_mana_value = Some(minimum);
                    }
                    self.activation_packet_fundable(&selected)
                })
        };
        self.visit_costed_activation_target_completions(a, extra, finished, &mut |targets| {
            let mut candidate = a.clone();
            candidate.item.targets = targets.to_vec();
            candidate.group = u16::MAX;
            if a.activation_choice.is_some() {
                return fund(&candidate);
            }
            let options = candidate.cost_options().count();
            (0..options).any(|slot| {
                candidate.select_cost(slot);
                fund(&candidate)
            })
        })
    }

    fn activation_target_choice_fundable(&self, a: &Announcement, target: Target) -> bool {
        let minimum = if a
            .additional_cost()
            .is_some_and(|c| c.kind.uses_target_mana_value())
        {
            let Target::Card(id) = target else {
                return false;
            };
            Some(self.object_mana_value(id))
        } else {
            None
        };
        self.activation_target_totals(a, target)
            .into_iter()
            .flatten()
            .any(|total| {
                let mut selected = a.clone();
                selected.total_cost = Some(total);
                selected.add_origin_life_cost(self.equip_hand_life_cost(a));
                if let Some(minimum) = minimum {
                    selected.initialize_cast_costs(false);
                    selected
                        .cast_costs
                        .as_mut()
                        .or_rollback("declared costs")
                        .target_mana_value = Some(minimum);
                }
                self.activation_packet_fundable(&selected)
            })
    }
    fn activation_exact_target_fundable(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        if a.total_cost.is_some() {
            return self.activation_packet_fundable(a);
        }
        let chosen = extra.or_else(|| {
            a.item
                .targets
                .first()
                .filter(|b| self.same_target_object(**b))
                .map(|b| b.target)
        });
        if finished && chosen.is_none() {
            return false;
        }
        let fund_choice = |proposal: &Announcement| {
            if let Some(target) = chosen {
                self.activation_target_choice_fundable(proposal, target)
            } else {
                let source = a.item.source.or_rollback("activation source");
                let StackKind::ActivatedAbility { ability } = a.item.kind else {
                    unreachable!()
                };
                TargetPrices::new(self, a.item.controller, source.object, source.card, ability)
                    .fund_best_target(
                        Some(&a.item),
                        a.plan
                            .single()
                            .or_rollback("one-target activation cost modifier")
                            .rule,
                        |target| self.activation_target_choice_fundable(proposal, target),
                    )
            }
        };
        if a.activation_choice.is_some() {
            return fund_choice(a);
        }
        let mut proposal = a.clone();
        let options = a.cost_options().count();
        (0..options).any(|slot| {
            proposal.select_cost(slot);
            fund_choice(&proposal)
        })
    }
    pub(super) fn visit_target_cost_direct_actions(
        &self,
        card: CardId,
        ability: u16,
        actor: Player,
        counter_payment: &Counters,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let definition = self.state.objects[card as usize].card;
        if definition.activation(ability).cost.additional.is_some() {
            return false;
        }
        let source = self.object_ref(card);
        let spec = match definition.activation(ability).targets.single() {
            Some(value) => value,
            None => return false,
        };
        let requested = match proposed {
            None => None,
            Some(Action::Activate {
                target: Some(t),
                payment,
                ..
            }) => Some((*t, *payment)),
            Some(_) => return false,
        };
        // The direct action has no external-cost decisions. Its activation
        // and life costs have already been checked by visit_activations.
        // It spends only the current pool. Mana-lot eligibility is checked
        // by the shared action filter, just as for untargeted activations.
        let prices = TargetPrices::new(self, actor, source, definition, ability);
        let target_subtype_tax = self.activation_subtype_target_tax_applies(
            actor,
            definition.activation(ability).targets,
            definition.activation(ability),
        );
        let subtype_taxes =
            target_subtype_tax.then(|| ability_evaluation::target_cost_index(self, actor));
        let exact = target_subtype_tax
            || definition.activation_target_color_discount(ability) != 0
            || self
                .activation_generic_discount_for_actor(actor, card, definition, ability)
                .leave_one
                != 0;
        let mut bases = Vec::new();
        let mut choices = Vec::new();
        let proposal = if exact {
            let packet = self.activation_packet(actor, card, ability);
            let mut a = self.payment_announcement(packet, counter_payment.clone(), None, None);
            let count = a.cost_options().count();
            for slot in 0..count {
                a.select_cost(slot);
                choices.push(a.raw_activation_choice());
            }
            let discounts = self.item_activation_discount(&a.item);
            let increase = self.item_activation_generic_increase(&a.item, false);
            Some((a, discounts, increase))
        } else {
            bases.extend(self.activation_mana_costs(actor, card, definition, ability, 0));
            None
        };
        let any_color = std::cell::OnceCell::new();
        self.visit_targets(spec.rule, actor, source, |target| {
            if requested.is_some_and(|(t, _)| t != target) {
                return false;
            }
            let mut rows = PaymentRows::new(
                self.state.players[actor.index()].mana,
                requested.map(|(_, p)| p),
            );
            let discount = prices.discount(target);
            let mut offer = |total: ManaCost| {
                let mut cost = cast_origins::PaymentRequirements::new(total.colored, total.generic);
                if total.colored[..5] != [0; 5]
                    && *any_color.get_or_init(|| {
                        cast_origins::activation_spends_any_color(self, actor, source, None)
                    })
                {
                    cost = cost.substitute(5);
                }
                rows.visit(cost.required, cost.generic, |payment| {
                    emit(Action::Activate {
                        card,
                        ability,
                        target: Some(target),
                        payment,
                        counter_payment: counter_payment.clone(),
                    })
                })
            };
            if let Some((a, discounts, increase)) = &proposal {
                let generic = subtype_taxes.as_ref().map_or(*increase, |taxes| {
                    let fee = taxes.candidate_fee(self, actor, target);
                    increase.saturating_add(u32::try_from(fee).unwrap_or(u32::MAX))
                });
                choices.iter().any(|&choice| {
                    a.activation_totals(choice, discounts.with_ordinary(discount), generic)
                        .into_iter()
                        .flatten()
                        .any(&mut offer)
                })
            } else {
                bases.iter().copied().any(|mut total| {
                    total.generic = u64::from(total.generic).saturating_sub(discount) as u32;
                    offer(total)
                })
            }
        })
    }
}
