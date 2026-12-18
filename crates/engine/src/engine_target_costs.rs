//! Target-aware cost proposals. Queries observe current facts; virtual funding
//! never changes which targets qualify. Only the final total enters mutable state.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct Completion<'a> {
    actor: Player,
    source: ObjectRef,
    definition: Card,
    plan: TargetPlan,
    chosen: &'a [BoundTarget],
    group: u16,
    extra: Option<Target>,
    finished: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct CostedTargetCompletion<'a> {
    item: &'a SpellView,
    plan: TargetPlan,
    optional_targets_help: bool,
    discount_for_creature: bool,
    discount_for_own_creature: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn visit_opposing_target_life_costs(
        &self,
        actor: Player,
        mut emit: impl FnMut(ObjectRef, u32) -> bool,
    ) -> bool {
        use crate::cards::StaticAbilityFragment::OpponentSpellsTargetingSourceLifeCost;
        let mut query = None;
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield || object.controller == actor {
                continue;
            }
            let reference = self.object_ref(id);
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    if let OpponentSpellsTargetingSourceLifeCost(amount) = *fragment
                        && amount != 0
                        && query
                            .get_or_insert_with(|| self.characteristic_query())
                            .continuous_group_available(reference, index, group)
                        && emit(reference, amount)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Distinct-target adjustments and one-off creature-target discounts are independent.
    fn target_mana_rates(
        &self,
        actor: Player,
        targets_source: impl Fn(ObjectRef) -> bool,
    ) -> (i64, u64, u64) {
        use crate::cards::StaticAbilityFragment::{
            ControlledPermanentTargetTax, ControlledSpellsTargetingCreatureReduction,
            OpponentSpellsTargetingSourceGenericCost, OpposingSpellTaxPerControlledKeywordCreature,
            SpellCostPerTarget,
        };
        let mut per_target = 0i64;
        let mut creature_discount = 0u64;
        let mut source_increase = 0u64;
        let mut counted_grants = false;
        let mut query = None;
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let (rate, discount, increase) = match *fragment {
                        SpellCostPerTarget { caster, change }
                            if caster.matches(object.controller, actor) =>
                        {
                            (change, 0, 0)
                        }
                        ControlledSpellsTargetingCreatureReduction(amount)
                            if object.controller == actor =>
                        {
                            (0, amount, 0)
                        }
                        OpponentSpellsTargetingSourceGenericCost(amount)
                            if object.controller != actor
                                && targets_source(self.object_ref(id)) =>
                        {
                            (0, 0, u64::from(amount))
                        }
                        ControlledPermanentTargetTax { .. }
                            if !counted_grants
                                && object.controller != actor
                                && object.zone == Zone::Battlefield =>
                        {
                            // The layer-six result includes every surviving grant. Visit
                            // each exact target once, even across distinct target groups.
                            counted_grants = true;
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            for (target, recipient) in self.state.objects.iter().enumerate() {
                                let target = target as CardId;
                                if recipient.zone == Zone::Battlefield
                                    && recipient.controller != actor
                                    && targets_source(self.object_ref(target))
                                {
                                    source_increase = source_increase
                                        .saturating_add(query.granted_target_tax(target));
                                }
                            }
                            continue;
                        }
                        OpposingSpellTaxPerControlledKeywordCreature { keyword, generic }
                            if object.controller != actor && object.zone == Zone::Battlefield =>
                        {
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            if !query.continuous_group_available(self.object_ref(id), index, group)
                            {
                                continue;
                            }
                            // Visit each recipient once. The predicate recognizes the
                            // bound battlefield incarnation, not just its physical card.
                            let count = self
                                .state
                                .objects
                                .iter()
                                .enumerate()
                                .filter(|&(target, creature)| {
                                    let target = target as CardId;
                                    creature.zone == Zone::Battlefield
                                        && creature.controller == object.controller
                                        && targets_source(self.object_ref(target))
                                        && self.is_creature(target)
                                        && query.keywords(target).contains(keyword)
                                })
                                .count() as u64;
                            source_increase = source_increase
                                .saturating_add(count.saturating_mul(u64::from(generic)));
                            continue;
                        }
                        _ => continue,
                    };
                    if object.zone == Zone::Battlefield
                        && query
                            .get_or_insert_with(|| self.characteristic_query())
                            .continuous_group_available(self.object_ref(id), index, group)
                    {
                        per_target = per_target.saturating_add(i64::from(rate));
                        creature_discount = creature_discount.saturating_add(u64::from(discount));
                        source_increase = source_increase.saturating_add(increase);
                    }
                }
            }
        }
        (per_target, creature_discount, source_increase)
    }

    fn target_creature_controller(&self, target: Target) -> Option<Player> {
        let Target::Card(id) = target else {
            return None;
        };
        (self.on_battlefield(id) && self.is_creature(id))
            .then(|| self.state.objects[id as usize].controller)
    }

    fn targets_creature(
        &self,
        targets: &[BoundTarget],
        extra: Option<Target>,
        owner: Option<Player>,
    ) -> bool {
        let qualifies = |target| {
            self.target_creature_controller(target)
                .is_some_and(|controller| owner.is_none_or(|wanted| wanted == controller))
        };
        extra.is_some_and(qualifies)
            || targets
                .iter()
                .any(|bound| self.same_target_object(*bound) && qualifies(bound.target))
    }

    /// CR 115.9 counts one object or player once across target clauses. The
    /// normal target visitor gives each stack object a single canonical target.
    pub(super) fn per_target_adjustments(
        &self,
        actor: Player,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> (u64, u64) {
        if targets.is_empty() && extra.is_none() {
            return (0, 0);
        }
        let (rate, creature_discount, source_increase) = self.target_mana_rates(actor, |source| {
            extra == Some(Target::Card(source.card)) || Self::targets_source(targets, source)
        });
        let discount = if creature_discount > 0 && self.targets_creature(targets, extra, None) {
            creature_discount
        } else {
            0
        };
        if rate == 0 {
            return (source_increase, discount);
        }
        let mut count = 0u64;
        for (index, bound) in targets.iter().enumerate() {
            if !targets[..index]
                .iter()
                .any(|previous| previous.target == bound.target && previous.object == bound.object)
            {
                count += 1;
            }
        }
        if extra.is_some_and(|target| !targets.iter().any(|bound| bound.target == target)) {
            count += 1;
        }
        let generic = rate.unsigned_abs().saturating_mul(count);
        if rate > 0 {
            (generic.saturating_add(source_increase), discount)
        } else {
            (source_increase, generic.saturating_add(discount))
        }
    }

    pub(super) fn cast_requires_target_payment(&self, actor: Player, card: Card) -> bool {
        if card.additional_target_mana().is_some()
            || card.additional_cost().is_some_and(|cost| {
                cost.kind == EffectChoiceKind::CollectEvidenceForTargetManaValue
            })
        {
            return true;
        }
        if card.x_symbols() > 0
            && match card.effect() {
                Effect::Spell(plan, _) | Effect::Aura(plan) => {
                    plan.chosen_x_exact_mana_value().is_some()
                }
                Effect::Modal(modes) => modes
                    .iter()
                    .any(|mode| mode.targets.chosen_x_exact_mana_value().is_some()),
                _ => false,
            }
        {
            return true;
        }
        let has_target = |plan: TargetPlan| match plan {
            TargetPlan::Single(spec) => spec.rule != TargetRule::None,
            TargetPlan::Groups(groups) => groups.iter().any(|spec| spec.rule != TargetRule::None),
        };
        let can_target = match card.effect() {
            Effect::Spell(plan, _) | Effect::Aura(plan) => has_target(plan),
            Effect::Modal(modes) => modes.iter().any(|mode| has_target(mode.targets)),
            _ => false,
        } || card.kicked_targets().is_some_and(has_target)
            || card.bargain_targets().is_some_and(has_target)
            || card
                .gift()
                .is_some_and(|gift| has_target(gift.promised_targets))
            || card
                .teamwork()
                .and_then(|teamwork| teamwork.paid_targets)
                .is_some_and(has_target);
        can_target && self.target_cost_rules_apply(actor)
    }

    fn target_cost_rules_apply(&self, actor: Player) -> bool {
        self.target_mana_rates(actor, |_| true) != (0, 0, 0)
            || self.visit_opposing_target_life_costs(actor, |_, _| true)
    }

    pub(super) fn announcement_requires_target_payment(&self, a: &Announcement) -> bool {
        a.own_creature_target_surcharge() != 0
            // A mutating spell acquires its target from the casting method.
            // Casting the same card normally has no such target.
            || (a.item.kind == StackKind::Spell
                && a.item.cast.is_some_and(|cast| cast.method == CastMethod::Mutate)
                && self.target_cost_rules_apply(a.item.controller))
            || a.item.source.is_some_and(|source| {
                self.cast_requires_target_payment(a.item.controller, source.card)
            })
    }

    /// Isolate changes in the set or number of targets available at each X.
    /// A homogeneous count-only discount is monotonic on each side of saturation.
    pub(super) fn add_target_price_x_cuts(&self, a: &Announcement, cuts: &mut Vec<u64>) -> bool {
        let card = a.item.source.expect("spell cost source").card;
        if !self.announcement_requires_target_payment(a) && !card.has_target_cost_modifier() {
            return false;
        }
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            for index in 0..modes.len() {
                let mut choice = a.clone();
                choice.item.mode = Some(index as u16);
                self.add_target_price_x_cuts_for_mode(&choice, cuts, false);
            }
            return false;
        }
        self.add_target_price_x_cuts_for_mode(a, cuts, true)
    }

    fn add_target_price_x_cuts_for_mode(
        &self,
        a: &Announcement,
        cuts: &mut Vec<u64>,
        allow_count_only: bool,
    ) -> bool {
        let Some((plan, program)) = a.item.program() else {
            return false;
        };
        let mut threshold_cuts = program
            .iter()
            .filter_map(|instruction| match *instruction {
                Instruction::DamageDividedScaled(AmountValue::ChosenXWithThresholdMultiplier {
                    minimum,
                    ..
                })
                | Instruction::DistributeCountersScaled {
                    total: AmountValue::ChosenXWithThresholdMultiplier { minimum, .. },
                    ..
                } => Some(u64::from(minimum)),
                _ => None,
            })
            .peekable();
        let threshold_division = threshold_cuts.peek().is_some();
        cuts.extend(threshold_cuts);
        let card = a.item.source.expect("spell cost source").card;
        let group = self
            .exact_x_target_group(&a.item)
            .map(|(group, _)| group)
            .or_else(|| {
                (card.targets_up_to_x()
                    || a.item.chosen_x_division_amount().is_some()
                    || program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::UpToTargets(AmountValue::ChosenX)
                                | Instruction::DistributeCountersX { .. }
                        )
                    }))
                .then_some(0)
            });
        if let Some((_, base)) = plan.chosen_x_exact_mana_value() {
            // A target of value v qualifies only at X = v. An optional target can
            // therefore change the price at v while leaving both neighbors unchanged.
            self.visit_item_targets(&a.item, *base, |target| {
                if let Target::Card(id) = target {
                    let value = self.object_mana_value(id);
                    cuts.extend([value, value.saturating_add(1)]);
                }
                false
            });
        }
        if let Some((spec, base)) = plan.chosen_x_mana_ceiling() {
            let strict = u64::from(matches!(spec.rule, TargetRule::ManaValueLessThanX { .. }));
            self.visit_item_targets(&a.item, *base, |target| {
                if let Target::Card(id) = target {
                    cuts.push(self.object_mana_value(id).saturating_add(strict));
                }
                false
            });
        }
        let Some(spec) = group.and_then(|group| plan.group(group)) else {
            return false;
        };
        let rule = match spec.rule {
            TargetRule::Grouped { base, .. } => *base,
            _ => plan
                .chosen_x_mana_ceiling()
                .map_or(spec.rule, |(_, base)| *base),
        };
        let mut count = 0u64;
        self.visit_item_targets(&a.item, rule, |_| {
            count += 1;
            false
        });
        let (per_target, creature_discount, source_increase) =
            self.target_mana_rates(a.item.controller, |_| true);
        let only_count = allow_count_only
            && !threshold_division
            && matches!(plan, TargetPlan::Single(_))
            && spec.rule.group_constraint().is_none()
            && plan.chosen_x_mana_ceiling().is_none()
            && per_target < 0
            && creature_discount == 0
            && source_increase == 0
            && a.own_creature_target_surcharge() == 0
            && card.additional_target_mana().is_none()
            && !card.has_target_cost_modifier()
            && a.additional_cost().is_none()
            && !self.visit_opposing_target_life_costs(a.item.controller, |_, _| true);
        if only_count {
            cuts.push(count);
            cuts.push(count + 1);
        } else {
            // Independent target groups and target-specific payments can make different
            // sizes affordable. Only actual candidates can create new cardinalities.
            cuts.extend(1..=count + 1);
        }
        only_count
    }

    pub(super) fn target_evidence_threshold(&self, a: &Announcement) -> Option<u64> {
        let additional = a.printed_additional_cost()?;
        if additional.kind != EffectChoiceKind::CollectEvidenceForTargetManaValue {
            return None;
        }
        // Independent target occurrences can bind the same permanent (CR 115.3).
        // Each chosen occurrence contributes its current value before payment.
        Some(
            a.item
                .targets
                .iter()
                .filter_map(|bound| bound.object)
                .map(|object| self.object_mana_value(object.card))
                .try_fold(0u64, u64::checked_add)
                .capacity("target evidence threshold exhausted"),
        )
    }

    fn targets_source(targets: &[BoundTarget], provider: ObjectRef) -> bool {
        targets.iter().any(|bound| {
            bound.target == Target::Card(provider.card) && bound.object == Some(provider)
        })
    }

    pub(super) fn locked_target_life_costs(&self, a: &Announcement) -> Vec<u32> {
        let mut fees = Vec::new();
        if !a.item.targets.is_empty() {
            self.visit_opposing_target_life_costs(a.item.controller, |source, amount| {
                if Self::targets_source(&a.item.targets, source) {
                    fees.push(amount);
                }
                false
            });
        }
        fees
    }

    fn costed_target_completion(
        &self,
        completion: &CostedTargetCompletion<'_>,
        targets: &mut Vec<BoundTarget>,
        group: u16,
        closed: bool,
        first_candidate: usize,
        test: &mut impl FnMut(&[BoundTarget]) -> bool,
    ) -> bool {
        let Some(spec) = completion.plan.group(group) else {
            return test(targets);
        };
        let count = targets.iter().filter(|bound| bound.group == group).count();
        let exact = self.exact_x_targets(completion.item, group);
        let min = exact.unwrap_or(usize::from(spec.min));
        let max = exact.map_or(spec.max, |count| count.min(spec.max));
        if count > max || min > max {
            return false;
        }
        if count >= min
            && self.costed_target_completion(completion, targets, group + 1, false, 0, test)
        {
            return true;
        }
        if closed || count == max {
            return false;
        }
        let one_more_creature = count >= min && !completion.optional_targets_help;
        let any_creature = one_more_creature
            && completion.discount_for_creature
            && !self.targets_creature(targets, None, None);
        let own_creature = one_more_creature
            && completion.discount_for_own_creature
            && !self.targets_creature(targets, None, Some(completion.item.controller));
        if one_more_creature && !any_creature && !own_creature {
            return false;
        }
        let mut index = 0;
        self.visit_item_targets(completion.item, spec.rule, |target| {
            let candidate = index;
            index += 1;
            if candidate < first_candidate
                || one_more_creature
                    && !self
                        .target_creature_controller(target)
                        .is_some_and(|player| {
                            any_creature || own_creature && player == completion.item.controller
                        })
                || targets
                    .iter()
                    .any(|b| b.group == group && b.target == target)
                || !self.target_group_compatible(spec.rule, group, targets, target)
            {
                return false;
            }
            let mut bound = self.bind_target(target);
            bound.group = group;
            targets.push(bound);
            let reachable =
                self.costed_target_completion(completion, targets, group, false, index, test);
            targets.pop();
            reachable
        })
    }

    pub(super) fn visit_costed_activation_target_completions(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
        emit: &mut impl FnMut(&[BoundTarget]) -> bool,
    ) -> bool {
        let mut targets = a.item.targets.clone();
        if let Some(target) = extra {
            let mut bound = self.bind_target(target);
            bound.group = a.group;
            targets.push(bound);
        }
        let completion = CostedTargetCompletion {
            item: &a.item,
            plan: a.plan,
            optional_targets_help: true,
            discount_for_creature: false,
            discount_for_own_creature: false,
        };
        self.costed_target_completion(&completion, &mut targets, a.group, finished, 0, emit)
    }

    pub(super) fn target_payment_fundable(
        &self,
        a: &Announcement,
        plan: TargetPlan,
        cost: ManaCost,
        offspring: Option<bool>,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        let mut providers = Vec::new();
        self.visit_opposing_target_life_costs(a.item.controller, |source, amount| {
            providers.push((source, amount));
            false
        });
        let mut proposal = a.clone();
        proposal.cost = Some(cost);
        if let Some(offspring) = offspring {
            proposal.item.cast.as_mut().unwrap().offspring = Some(offspring);
        }
        let source = proposal.item.source.expect("spell cost source");
        let base = Self::announcement_base_cost(&proposal);
        let harmonizer = proposal.harmonizer.flatten();
        let discount = harmonizer
            .and_then(|reference| self.harmonizer_discount(&proposal.item, reference))
            .unwrap_or(0);
        let reduction = Self::announcement_optional_reduction(&proposal).saturating_add(discount);
        let mut targets = a.item.targets.clone();
        if let Some(target) = extra {
            let mut bound = self.bind_target(target);
            bound.group = a.group;
            targets.push(bound);
        }
        let (change_per_target, creature_discount, source_increase) =
            self.target_mana_rates(a.item.controller, |_| true);
        let completion = CostedTargetCompletion {
            item: &a.item,
            plan,
            optional_targets_help: source.card.target_cost_reduction().is_some()
                || change_per_target < 0,
            discount_for_creature: creature_discount > 0,
            discount_for_own_creature: a.own_creature_target_surcharge() > 0,
        };
        proposal.group = u16::MAX;
        let mut fund = |targets: &[BoundTarget]| {
            proposal.item.targets = targets.to_vec();
            let Some(total) =
                self.target_proposal_total(&proposal, base, plan, None, true, reduction)
            else {
                return false;
            };
            let mut choice = proposal.clone();
            // Install ordinary costs first so matching life amounts stay separate.
            choice.cast_costs.get_or_insert_with(Default::default);
            if let Some(threshold) = self.target_evidence_threshold(&choice) {
                choice.lock_target_evidence(threshold);
            }
            choice.initialize_cast_costs(convoke::item_cost_potential(self, &choice.item));
            choice.add_target_life_costs(providers.iter().filter_map(|&(provider, amount)| {
                Self::targets_source(targets, provider).then_some(amount)
            }));
            self.harmonize_proposal_fundable(&choice, harmonizer, total)
        };
        // When only the number of targets affects the price, every subset of a
        // given size costs the same. Check the cheapest reachable size in one
        // pass, even for "any number" of targets on a large battlefield.
        if change_per_target != 0
            && creature_discount == 0
            && source_increase == 0
            && a.own_creature_target_surcharge() == 0
            && providers.is_empty()
            && source.card.additional_target_mana().is_none()
            && !source.card.has_target_cost_modifier()
            && a.additional_cost().is_none()
            && a.group == 0
            && let TargetPlan::Single(spec) = plan
            && spec.rule.group_constraint().is_none()
        {
            let exact = self.exact_x_targets(&a.item, 0);
            let min = exact.unwrap_or(usize::from(spec.min));
            let max = exact.map_or(spec.max, |x| x.min(spec.max));
            if min > max || targets.len() > max {
                return false;
            }
            let preferred = if change_per_target < 0 { max } else { min };
            if !finished && targets.len() < preferred {
                self.visit_item_targets(&a.item, spec.rule, |candidate| {
                    if !targets.iter().any(|bound| bound.target == candidate) {
                        targets.push(self.bind_target(candidate));
                    }
                    targets.len() == preferred
                });
            }
            return targets.len() >= min && fund(&targets);
        }
        self.costed_target_completion(&completion, &mut targets, a.group, finished, 0, &mut fund)
    }

    pub(super) fn target_payment_announcement_fundable(
        &self,
        a: &Announcement,
        cost: ManaCost,
    ) -> bool {
        let source = a.item.source.expect("spell cost source");
        if a.needs_kicker() {
            let independent = source.card.independent_kicker_costs().is_some();
            return source.card.kicker_selections().any(|slots| {
                let mut proposal = a.clone();
                proposal
                    .item
                    .cast
                    .as_mut()
                    .unwrap()
                    .choose_kicker(slots, independent);
                proposal.plan = self.target_spec(&proposal.item);
                self.target_payment_announcement_fundable(&proposal, cost)
            });
        }
        if a.needs_bargain() || a.needs_evidence() || a.needs_gift() || a.needs_blight() {
            return [false, true].into_iter().any(|pay| {
                let mut proposal = a.clone();
                let cast = proposal.item.cast.as_mut().unwrap();
                if a.needs_bargain() {
                    cast.bargain = Some(pay);
                } else if a.needs_evidence() {
                    cast.evidence = Some(pay);
                } else if a.needs_gift() {
                    cast.gift = Some(if pay {
                        GiftDeclaration::Promised {
                            beneficiary: a.item.controller.other(),
                        }
                    } else {
                        GiftDeclaration::Declined
                    });
                } else {
                    cast.blight = Some(pay);
                }
                proposal.plan = self.target_spec(&proposal.item);
                self.target_payment_announcement_fundable(&proposal, cost)
            });
        }
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            return modes.iter().enumerate().any(|(index, _)| {
                if !self.item_mode_eligible(&a.item, index)
                    || !self.teamwork_mode_allowed(&a.item, index)
                    || !self.blight_mode_allowed(&a.item, index)
                {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.item.mode = Some(u16::try_from(index).expect("mode index"));
                proposal.plan = self.target_spec(&proposal.item);
                Self::with_tiered_mana(cost, &proposal.item).is_some_and(|total| {
                    self.target_payment_announcement_fundable(&proposal, total)
                })
            });
        }
        if let Some(index) = a.item.mode.map(usize::from)
            && (!self.teamwork_mode_allowed(&a.item, index)
                || !self.blight_mode_allowed(&a.item, index))
        {
            return false;
        }
        let cast = a.item.cast.expect("spell cast choices");
        if cast.method == CastMethod::Normal
            && a.source_mana_alternative().is_none()
            && a.independent_additional_mana().is_none()
            && !cast.flash_surcharge
            && !self.spell_cost_option_available_for_definition(
                a.item.controller,
                source.id,
                a.cost_before_exile_play_surcharge(cost),
                source.card,
            )
        {
            return false;
        }
        if cast.method.is_harmonize() && a.harmonizer.is_none() {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            return self.harmonize_choice_fundable(&proposal, None)
                || (0..self.state.objects.len()).any(|id| {
                    self.harmonize_choice_fundable(&proposal, Some(self.object_ref(id as CardId)))
                });
        }
        let mut proposal = a.clone();
        proposal.cost = Some(cost);
        if let Some(result) = proposal.undeclared_forage_fundable(|declared| {
            self.announcement_target_fundable(declared, None, Some(cost), None, None, false)
        }) {
            return result;
        }
        self.announcement_target_fundable(&proposal, None, Some(cost), None, None, false)
    }

    fn completion_qualification(
        &self,
        c: &Completion<'_>,
        rule: TargetRule,
        prefer_matching: bool,
    ) -> Option<bool> {
        let matches =
            |target| self.cast_target_matches(rule, c.actor, c.source, c.definition, target);
        let mut qualifies = c
            .chosen
            .iter()
            .any(|b| self.same_target_object(*b) && matches(b.target))
            || c.extra.is_some_and(matches);
        let mut group = 0;
        while let Some(spec) = c.plan.group(group) {
            let count = c.chosen.iter().filter(|b| b.group == group).count()
                + usize::from(group == c.group && c.extra.is_some());
            if count > spec.max {
                return None;
            }
            let closed = group < c.group || group == c.group && c.finished || count == spec.max;
            if closed {
                if count < usize::from(spec.min) {
                    return None;
                }
            } else {
                let mut available = 0;
                let mut can_qualify = false;
                let mut nonmatching = 0usize;
                self.visit_cast_targets(spec.rule, c.actor, c.source, c.definition, |target| {
                    if target == Target::Card(c.source.card)
                        || c.chosen
                            .iter()
                            .any(|b| b.group == group && b.target == target)
                        || group == c.group && c.extra == Some(target)
                    {
                        return false;
                    }
                    available += 1;
                    can_qualify |= matches(target);
                    nonmatching += usize::from(!matches(target));
                    false
                });
                if count + available < usize::from(spec.min) {
                    return None;
                }
                // A discount may choose a qualifying target. An increase is
                // unavoidable only when every legal completion includes one.
                qualifies |= if prefer_matching {
                    count < spec.max && can_qualify
                } else {
                    count + nonmatching < usize::from(spec.min)
                };
            }
            group += 1;
        }
        Some(qualifies)
    }
    fn completion_modifiers(&self, c: &Completion<'_>) -> Option<(bool, bool)> {
        let reduced = match c.definition.target_cost_reduction() {
            Some(r) => self.completion_qualification(c, r.rule, true)?,
            None => false,
        };
        let increased = match c.definition.target_cost_increase() {
            Some(r) => self.completion_qualification(c, r.rule, false)?,
            None => false,
        };
        Some((reduced, increased))
    }
    pub(super) fn with_additional_target_mana(
        mut base: ManaCost,
        definition: Card,
        targets: usize,
    ) -> Option<ManaCost> {
        if let Some(mana) = definition.additional_target_mana() {
            let additional = u32::try_from(targets.saturating_sub(1)).ok()?;
            for (amount, extra) in base.colored.iter_mut().zip(mana.colored) {
                *amount = amount.checked_add(extra.checked_mul(additional)?)?;
            }
            base.generic = base
                .generic
                .checked_add(mana.generic.checked_mul(additional)?)?;
        }
        Some(base)
    }

    /// A proposal before targets are complete uses a legal completion; the
    /// final locked total uses the concrete bound target identities instead.
    pub(super) fn target_proposal_total(
        &self,
        a: &Announcement,
        base: ManaCost,
        plan: TargetPlan,
        extra: Option<Target>,
        finished: bool,
        reduction: u64,
    ) -> Option<ManaCost> {
        self.target_proposal_with_order(a, base, plan, extra, finished, reduction, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn target_proposal_with_order(
        &self,
        a: &Announcement,
        base: ManaCost,
        plan: TargetPlan,
        extra: Option<Target>,
        finished: bool,
        reduction: u64,
        order: Option<&mut spell_costs::ReductionOrder>,
    ) -> Option<ManaCost> {
        let source = a.item.source.expect("spell cost source");
        let c = Completion {
            actor: a.item.controller,
            source: a.item.target_source(),
            definition: source.card,
            plan,
            chosen: &a.item.targets,
            group: a.group,
            extra,
            finished,
        };
        let (reduced, increased) = self.completion_modifiers(&c)?;
        let (per_target_increase, per_target_reduction) =
            self.per_target_adjustments(c.actor, c.chosen, c.extra);
        let surcharge = a.own_creature_target_surcharge();
        let route_increase =
            if surcharge != 0 && !self.targets_creature(c.chosen, c.extra, Some(c.actor)) {
                u64::from(surcharge)
            } else {
                0
            };
        let target_count = c.chosen.len() + usize::from(c.extra.is_some());
        let base = Self::with_additional_target_mana(base, source.card, target_count)?;
        let x = u64::from(a.item.x.unwrap_or(0));
        let extra = (u64::from(a.payment_x_symbols()) * x).checked_add(
            source
                .card
                .target_cost_increase()
                .filter(|_| increased)
                .map_or(0, |r| u64::from(r.generic)),
        )?;
        let discount = source
            .card
            .target_cost_reduction()
            .filter(|_| reduced)
            .map_or(
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                |r| r.discount,
            );
        self.spell_total_with_reductions_and_types(
            a.item.controller,
            source.id,
            base,
            source.card,
            source.card.fixed_mana_value() + u64::from(source.card.x_symbols()) * x,
            extra
                .checked_add(per_target_increase)?
                .checked_add(route_increase)?,
            discount,
            reduction.saturating_add(per_target_reduction),
            spell_costs::SpellCostTraits::from_item(&a.item),
            order,
        )
    }
    fn target_total(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        qualifies: (bool, bool),
        extra_increase: u64,
        extra_reduction: u64,
    ) -> Option<ManaCost> {
        let definition = self.effective_spell_card(id);
        let discount = definition
            .target_cost_reduction()
            .filter(|_| qualifies.0)
            .map_or(
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                |rule| rule.discount,
            );
        self.spell_total_with_reductions(
            actor,
            id,
            base,
            definition,
            definition.fixed_mana_value(),
            definition
                .target_cost_increase()
                .filter(|_| qualifies.1)
                .map_or(0, |r| u64::from(r.generic))
                .checked_add(extra_increase)?,
            discount,
            extra_reduction,
        )
    }
    pub(super) fn target_spell_cost(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        targets: &[BoundTarget],
    ) -> Option<ManaCost> {
        let extra = self
            .state
            .announcing
            .as_ref()
            .filter(|a| {
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id
                    == id
                    && a.item.controller == actor
            })
            .map_or(0, Self::announcement_optional_reduction);
        self.target_spell_cost_with_extra(actor, id, base, targets, extra)
    }
    pub(super) fn target_spell_cost_with_extra(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        targets: &[BoundTarget],
        extra: u64,
    ) -> Option<ManaCost> {
        let card = self.effective_spell_card(id);
        let reduced = card.target_cost_reduction().is_some_and(|r| {
            targets.iter().any(|b| {
                self.same_target_object(*b)
                    && self.cast_target_matches(r.rule, actor, self.object_ref(id), card, b.target)
            })
        });
        let increased = self.target_spell_increase(actor, id, card, targets);
        let base = Self::with_additional_target_mana(base, card, targets.len())?;
        let (per_target_increase, per_target_reduction) =
            self.per_target_adjustments(actor, targets, None);
        self.target_total(
            actor,
            id,
            base,
            (reduced, increased != 0),
            per_target_increase,
            extra.saturating_add(per_target_reduction),
        )
    }
    pub(super) fn target_spell_increase(
        &self,
        actor: Player,
        id: CardId,
        card: Card,
        targets: &[BoundTarget],
    ) -> u64 {
        card.target_cost_increase()
            .filter(|r| {
                targets.iter().any(|b| {
                    self.same_target_object(*b)
                        && self.cast_target_matches(
                            r.rule,
                            actor,
                            self.object_ref(id),
                            card,
                            b.target,
                        )
                })
            })
            .map_or(0, |r| u64::from(r.generic))
    }
    pub(super) fn initial_target_cost_fundable(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
    ) -> bool {
        let source = self.object_ref(id);
        let card = self.effective_spell_card(id);
        let available = |plan| {
            let c = Completion {
                actor,
                source,
                definition: card,
                plan,
                chosen: &[],
                group: 0,
                extra: None,
                finished: false,
            };
            self.completion_modifiers(&c).is_some_and(|qualifies| {
                self.target_total(actor, id, base, qualifies, 0, 0)
                    .is_some_and(|total| self.spell_can_fund_total(actor, id, total, None))
            })
        };
        match card.effect() {
            Effect::Modal(modes) => modes.iter().enumerate().any(|(index, mode)| {
                self.spell_mode_eligible(actor, source, card, index) && available(mode.targets)
            }),
            Effect::Spell(plan, _) | Effect::Aura(plan) => available(plan),
            _ => available(TargetPlan::NONE),
        }
    }
    pub(super) fn announcement_target_fundable(
        &self,
        a: &Announcement,
        plan: Option<TargetPlan>,
        cost: Option<ManaCost>,
        offspring: Option<bool>,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        if !self.exact_x_targets_fundable(a, extra, finished) {
            return false;
        }
        if let StackKind::ActivatedAbility { ability } = a.item.kind
            && (Self::activation_target_sensitive(
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                ability,
            ) || self.item_has_equipment_activation_target_discount(&a.item))
        {
            return self.announcement_activation_target_fundable(a, extra, finished);
        }
        if a.item.kind != StackKind::Spell || !a.pay_window {
            return true;
        }
        let card = a.item.source.expect("spell cost source").card;
        let target_payment = self.announcement_requires_target_payment(a);
        if !target_payment && !card.has_target_cost_modifier() {
            return true;
        }
        if plan.is_none()
            && a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            return modes.iter().enumerate().any(|(index, mode)| {
                self.item_mode_eligible(&a.item, index)
                    && self.announcement_target_fundable(
                        a,
                        Some(mode.targets),
                        cost,
                        offspring,
                        extra,
                        finished,
                    )
            });
        }
        let plan = plan.unwrap_or_else(|| {
            if a.plan == TargetPlan::NONE {
                self.target_spec(&a.item)
            } else {
                a.plan
            }
        });
        let test = |cost| {
            if target_payment {
                return self.target_payment_fundable(a, plan, cost, offspring, extra, finished);
            }
            let mut base = Self::with_offspring_cost(
                cost,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                offspring.unwrap_or_else(|| a.item.cast.is_some_and(|c| c.offspring == Some(true))),
            );
            base = Self::with_kicker_cost(
                base,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                a.item.cast.as_ref(),
            );
            if a.forage
                .as_ref()
                .is_some_and(|f| f.route == Some(ForageRoute::Black))
            {
                base.colored[2] = base.colored[2]
                    .checked_add(1)
                    .capacity("forage alternative mana cost exhausted");
            }
            self.target_proposal_total(
                a,
                a.apply_defiler_reductions(base),
                plan,
                extra,
                finished,
                Self::announcement_optional_reduction(a).saturating_add(
                    a.harmonizer
                        .flatten()
                        .and_then(|r| self.harmonizer_discount(&a.item, r))
                        .unwrap_or(0),
                ),
            )
            .is_some_and(|total| {
                if a.tap_payment().is_some() {
                    return self.waterbend_spell_total_fundable(a, total);
                }
                if a.independent_additional_mana().is_some() {
                    let mut proposal = a.clone();
                    proposal.cast_costs.get_or_insert_with(Default::default);
                    return self.harmonize_proposal_fundable(
                        &proposal,
                        a.harmonizer.flatten(),
                        total,
                    );
                }
                if a.item.cast.is_some_and(|c| c.method.is_harmonize())
                    || a.cost_discount_count().is_some()
                    || a.has_ordered_origin_payment()
                    || a.has_ordered_life_cost()
                {
                    return self.harmonize_proposal_fundable(a, a.harmonizer.flatten(), total);
                }
                self.announcement_spell_total_fundable(
                    a,
                    total,
                    a.forage.as_ref().and_then(|f| f.route),
                )
            })
        };
        if let Some(cost) = cost.or(a.cost) {
            test(cost)
        } else {
            a.cost_options().any(test)
        }
    }
    pub(super) fn provisional_target_cost(&self, a: &Announcement, base: ManaCost) -> ManaCost {
        let c = Completion {
            actor: a.item.controller,
            source: a.item.target_source(),
            definition: a.item.source.expect("cost source").card,
            plan: a.plan,
            chosen: &a.item.targets,
            group: a.group,
            extra: None,
            finished: false,
        };
        let qualifies = self
            .completion_modifiers(&c)
            .expect("completable target cost");
        self.target_total(
            a.item.controller,
            a.item
                .source
                .expect("cost announcement has object source")
                .id,
            base,
            qualifies,
            0,
            Self::announcement_optional_reduction(a),
        )
        .expect("validated provisional cost")
    }
}
