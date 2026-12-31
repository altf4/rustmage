//! Real nonmana source quantities and untargeted resolution counter costs.
use super::*;

/// Allocation domain after reserving pool space for mana replacements. Fixed
/// and flexible storage abilities share the same quantity and membership code.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) struct CounterMana {
    pub(super) capacity: Mana,
}

impl CounterMana {
    pub(super) fn new(mask: u8, available: Mana) -> Self {
        Self {
            capacity: std::array::from_fn(|i| {
                if mask & (1 << i) == 0 {
                    0
                } else {
                    available[i]
                }
            }),
        }
    }

    pub(super) fn limit(self, counters: u64) -> u64 {
        counters.min(self.capacity.into_iter().map(u64::from).sum())
    }

    pub(super) fn contains(self, amount: u64, output: Mana) -> bool {
        output.iter().map(|&n| u64::from(n)).sum::<u64>() == amount
            && output
                .into_iter()
                .zip(self.capacity)
                .all(|(n, cap)| n <= cap)
    }

    /// Enumerate small choices exactly. Larger domains accept any exact raw
    /// allocation. Supply bounded indexed choices covering each color and
    /// the enclosing payment's unmet colored requirements before generic mana.
    pub(super) fn visit(
        self,
        amount: u64,
        requested: Option<Mana>,
        preferred: Mana,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        if let Some(output) = requested {
            return self.contains(amount, output) && emit(output);
        }
        if amount <= 5 {
            return crate::cards::visit_mana_splits(self.capacity.map(u64::from), amount, |m| {
                emit(m.map(|n| n as u32))
            });
        }
        // With a partial payment of a colored cost, the other sources
        // may be able to supply only a particular subset of symbols.
        // Enumerate only the outstanding colored pips, never a large X.
        let due: [u64; 6] = std::array::from_fn(|i| u64::from(preferred[i].min(self.capacity[i])));
        let total = due.iter().sum::<u64>();
        let partial = amount < total && total <= 12;
        if partial && crate::cards::visit_mana_splits(due, amount, |m| emit(m.map(|n| n as u32))) {
            return true;
        }
        let mut seen = [[0; 6]; 12];
        let mut count = 0;
        for needs in [preferred, [0; 6]] {
            for start in 0..6 {
                if self.capacity[start] == 0 {
                    continue;
                }
                let mut left = amount;
                let mut output = [0; 6];
                for plan in [needs, self.capacity] {
                    for offset in 0..6 {
                        let i = (start + offset) % 6;
                        let units = left.min(u64::from(plan[i].min(self.capacity[i] - output[i])));
                        output[i] += units as u32;
                        left -= units;
                    }
                }
                if partial && output.iter().zip(due).all(|(&n, cap)| u64::from(n) <= cap) {
                    continue;
                }
                if left == 0 && !legality_work::rows(&seen[..count]).contains(&output) {
                    if emit(output) {
                        return true;
                    }
                    seen[count] = output;
                    count += 1;
                }
            }
            if preferred == [0; 6] {
                break;
            }
        }
        false
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn source_counter_mana_x(&self) -> Option<CounterKind> {
        let StackKind::ActivatedAbility { ability } = self.kind else {
            return None;
        };
        let definition = self.source?.card.activation(ability);
        definition
            .source_counter_uses_mana_x()
            .then(|| definition.source_counter_cost())
            .flatten()
    }

    pub(super) fn source_counter_cost(&self) -> Option<CounterKind> {
        match self.kind {
            StackKind::ActivatedAbility { ability } => {
                self.source?.card.activation(ability).source_counter_cost()
            }
            _ => None,
        }
    }
}
impl Announcement {
    pub(super) fn declare_x(&mut self, value: u32) {
        self.item.x = Some(value);
        if let Some(kind) = self.item.source_counter_mana_x() {
            let amount = u64::from(value);
            self.counter_payment = Counters::of(kind, amount);
            self.item.source_counter_payment = Some(SourceCounterPaymentView {
                kind,
                amount,
                paid: false,
            });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_printed_activation_counter_payments(
        &self,
        actor: Player,
        source: CardId,
        ability: &ActivatedAbility,
        proposed: Option<&Action>,
        mut visit: impl FnMut(Counters) -> bool,
    ) -> bool {
        let Some((kind, mask)) = ability.variable_counter_mana() else {
            return self.visit_activation_counter_payments(
                actor,
                ability,
                self.counter_amounts(source),
                visit,
            );
        };
        let maximum = self
            .counter_mana_domain(actor, source, mask)
            .limit(self.counter_count(source, kind));
        if let Some(Action::ActivateMana {
            counter_payment, ..
        }) = proposed
        {
            let amount = counter_payment.get(kind);
            return amount <= maximum
                && *counter_payment == Counters::of(kind, amount)
                && visit(counter_payment.clone());
        }
        let visit_amount = |amount| visit(Counters::of(kind, amount));
        if maximum <= 64 {
            (0..=maximum).any(visit_amount)
        } else {
            // The announcement presents the full compact quantity domain.
            [0, maximum / 2, maximum].into_iter().any(visit_amount)
        }
    }

    pub(super) fn counter_mana_domain(
        &self,
        actor: Player,
        source: CardId,
        mask: u8,
    ) -> CounterMana {
        let pool = self.state.players[actor.index()].mana;
        let capacity = mana_tap_bonus::capture(self, actor, source, false)
            .with_event_effects(self, actor, Some(self.object_ref(source)))
            .unreplaced_capacity(pool.map(|amount| u32::MAX - amount));
        CounterMana::new(mask, capacity)
    }

    /// At most one amount per distinct eligible target mana value, even if the
    /// source has billions of loyalty counters. Preserve ordinary activation
    /// funding, including taxes and the exact counters reserved for payment.
    pub(super) fn loyalty_target_amounts(&self, a: &Announcement, base: TargetRule) -> Vec<u64> {
        let source = a.item.source.or_rollback("loyalty activation source");
        let available = self.counter_count(source.id, CounterKind::Loyalty);
        let mut values = Vec::new();
        self.visit_item_targets(&a.item, base, |target| {
            if let Target::Card(card) = target {
                let value = self.object_mana_value(card);
                if value <= available {
                    values.push(value);
                }
            }
            false
        });
        linear::order(&mut values, |&v| u128::from(v));
        values.dedup();
        let mut values: Vec<_> = linear::price_bands(values.into_iter()).collect();
        values.retain(|&amount| {
            let mut candidate = a.clone();
            candidate.item.loyalty_x = Some(amount);
            candidate.item.x = u32::try_from(amount).ok();
            candidate.counter_payment = Counters::of(CounterKind::Loyalty, amount);
            candidate.item.source_counter_payment = Some(SourceCounterPaymentView {
                kind: CounterKind::Loyalty,
                amount,
                paid: false,
            });
            candidate.plan = self.target_spec(&candidate.item);
            candidate
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&candidate, cost))
        });
        values
    }
    /// A ceiling on the target's mana value gives one contiguous payment
    /// interval beginning at the cheapest legal target.
    pub(super) fn counter_target_minimum(&self, item: &SpellView, base: TargetRule) -> Option<u64> {
        let mut minimum = None;
        self.visit_item_targets(item, base, |target| {
            if let Target::Card(card) = target {
                let value = self.object_mana_value(card);
                minimum = Some(minimum.map_or(value, |old: u64| old.min(value)));
            }
            minimum == Some(0)
        });
        minimum
    }
    /// A compact u64 domain for either an announcement or a resolving transfer.
    pub fn source_counter_choice(&self) -> Option<SourceCounterChoiceView> {
        self.choice_hint(|| self.read_source_counter_choice(true))
    }
    fn read_source_counter_choice(&self, list_fundable: bool) -> Option<SourceCounterChoiceView> {
        if !matches!(self.state.pending, Pending::SourceCounterAmount { .. }) {
            return None;
        }
        let Some(a) = &self.state.announcing else {
            return self.counter_transfer_choice().map(|(domain, _, _)| domain);
        };
        let kind = a.item.source_counter_cost()?;
        let source = a.item.source?;
        let object = self.state.objects.get(source.object.card as usize)?;
        if object.zone != Zone::Battlefield
            || self.object_ref(source.id) != source.object
            || object.controller != a.item.controller
        {
            return None;
        }
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return None;
        };
        let mut values = source
            .card
            .activation(ability)
            .loyalty_target_value_base()
            .map(|base| self.loyalty_target_amounts(a, base));
        let mut maximum = match &values {
            Some(values) => *values.last()?,
            None => self.counter_count(source.id, kind),
        };
        let definition = source.card.activation(ability);
        if let Some((_, mask)) = definition.variable_counter_mana() {
            maximum = self
                .counter_mana_domain(a.item.controller, source.id, mask)
                .limit(maximum);
        }
        let mut minimum = if let Some((_, base)) = definition.counter_target_ceiling() {
            self.counter_target_minimum(&a.item, base)?
        } else {
            0
        };
        if legality_work::rows(definition.program).contains(&Instruction::TargetsExactlyX) {
            let rule = definition.targets.single()?.rule;
            let mut targets = 0u64;
            self.visit_item_targets(&a.item, rule, |_| {
                targets += 1;
                targets >= maximum
            });
            maximum = maximum.min(targets);
        }
        if list_fundable && definition.variable_counter_mana().is_some() && maximum <= 64 {
            let mut fundable = 0u128;
            if self
                .visit_fundable_mana_counter_amounts(None, &mut |amount| {
                    if amount <= maximum {
                        fundable |= 1u128 << amount;
                    }
                    false
                })
                .is_some()
            {
                if fundable == 0 {
                    return None;
                }
                minimum = u64::from(fundable.trailing_zeros());
                maximum = u64::from(u128::BITS - 1 - fundable.leading_zeros());
                if maximum - minimum + 1 != u64::from(fundable.count_ones()) {
                    values = Some(
                        (minimum..=maximum)
                            .filter(|&amount| fundable & (1u128 << amount) != 0)
                            .collect(),
                    );
                }
            }
        }
        if maximum < minimum {
            return None;
        }
        Some(SourceCounterChoiceView {
            source: source.object,
            kind,
            minimum,
            maximum,
            values,
        })
    }

    pub(super) fn source_counter_amount_legal(&self, amount: u64) -> bool {
        // A raw proposal needs one witness, even for a small enumerable domain.
        self.choice_hint(|| {
            self.read_source_counter_choice(false)
                .is_some_and(|domain| {
                    domain.contains(amount)
                        && self
                            .visit_fundable_mana_counter_amounts(Some(amount), &mut |_| true)
                            .unwrap_or(true)
                })
        })
    }
    fn counter_transfer_choice(&self) -> Option<(SourceCounterChoiceView, ObjectRef, Player)> {
        let resolution = self.state.resolving.as_ref()?;
        // The resolving prompt belongs to the instruction just consumed. The
        // packet retains the exact source, target group and choice controller.
        let Instruction::ChooseAmountToMoveCountersFromSource(kind) =
            *resolution.program.get(resolution.pc.checked_sub(1)?)?
        else {
            return None;
        };
        let source = resolution.item.source?.object;
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return None;
        }
        let [bound] = resolution.item.targets.as_slice() else {
            return None;
        };
        if bound.group != resolution.target_group {
            return None;
        }
        let recipient = bound.object?;
        let maximum = self.counter_count(source.card, kind);
        if maximum == 0
            || source == recipient
            || !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
            || !self.is_creature(recipient.card)
            || replacements::counter_kind_prohibited(self, recipient, kind)
        {
            return None;
        }
        Some((
            SourceCounterChoiceView {
                source,
                kind,
                minimum: 0,
                maximum,
                values: None,
            },
            recipient,
            resolution.item.controller,
        ))
    }
    pub(super) fn offer_counter_transfer(&mut self) -> bool {
        let Some((_, _, player)) = self.counter_transfer_choice() else {
            return false;
        };
        self.state.pending = Pending::SourceCounterAmount { player };
        true
    }
    pub(super) fn choose_source_counter_amount(&mut self, amount: u64) {
        if self.state.announcing.is_none() {
            let (domain, recipient, player) = self
                .counter_transfer_choice()
                .or_rollback("source counter transfer");
            if amount != 0 {
                self.move_permanent_counters(
                    domain.source,
                    recipient,
                    player,
                    Counters::of(domain.kind, amount),
                );
            }
            self.run_program();
            return;
        }
        // Membership is already checked. Do not rebuild the payment menu
        // to recover the printed counter kind during execution.
        let kind = self
            .state
            .active_announcement()
            .item
            .source_counter_cost()
            .or_rollback("source counter choice");
        let a = self.state.active_announcement_mut();
        a.counter_payment = Counters::of(kind, amount);
        let loyalty_ability = matches!(a.item.kind, StackKind::ActivatedAbility { ability }
            if a.item.source.is_some_and(|source| source.card.activation(ability).cost.loyalty.is_some()));
        if kind == CounterKind::Loyalty && loyalty_ability {
            a.item.loyalty_x = Some(amount);
            a.item.x = u32::try_from(amount).ok();
        }
        a.item.source_counter_payment = Some(SourceCounterPaymentView {
            kind,
            amount,
            paid: false,
        });
        let definition = match a.item.kind {
            StackKind::ActivatedAbility { ability } => a
                .item
                .source
                .or_rollback("counter source")
                .card
                .activation(ability),
            _ => unreachable!("activated counter cost"),
        };
        let exact = legality_work::rows(definition.program).contains(&Instruction::TargetsExactlyX);
        if let Some((_, mask)) = definition.variable_counter_mana() {
            let mut production = [0; 6];
            if mask.is_power_of_two() {
                production[mask.trailing_zeros() as usize] =
                    u32::try_from(amount).capacity("selected mana amount");
            }
            a.production = Some(production);
            if let Some(output) = a.mana_output.as_mut() {
                output.recipe = if amount == 0 || mask.is_power_of_two() {
                    ManaProduction::Fixed(production)
                } else {
                    ManaProduction::Combination { mask, amount }
                };
            }
        }
        if exact {
            a.item.x = Some(u32::try_from(amount).capacity("target count fits X"));
        }
        if loyalty_ability || exact || definition.counter_target_ceiling().is_some() {
            let plan = self.target_spec(&self.state.active_announcement().item);
            self.state.active_announcement_mut().plan = plan;
        }
        self.continue_announcement_choices(false);
    }
    pub(super) fn resolution_counter_candidate(
        &self,
        player: Player,
        object: ObjectRef,
        bearer_kinds: u16,
    ) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && self.object_ref(object.card) == object
                    && o.controller == player
                    && (bearer_kinds == 0
                        || ability_world::CharacteristicWorld::kinds(self, object.card)
                            & bearer_kinds
                            != 0)
            })
    }
    pub(super) fn visit_resolution_counter_payments(
        &self,
        player: Player,
        bearer_kinds: u16,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        for id in 0..self.state.objects.len() {
            let object = self.object_ref(id as CardId);
            if !self.resolution_counter_candidate(player, object, bearer_kinds) {
                continue;
            }
            for counter in CounterKind::ALL {
                if self.counter_count(object.card, counter) > 0
                    && emit(Action::ChooseCreatureCounterCost { object, counter })
                {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn pay_resolution_counter(&mut self, object: ObjectRef, counter: CounterKind) {
        let resolution = self.state.active_resolution_mut();
        let kind = resolution.choice.take().or_rollback("pending choice").kind;
        debug_assert!(kind.resolution_counter_kinds().is_some());
        let player = resolution.item.controller;
        self.pay_counters(object.card, &Counters::of(counter, 1));
        if kind == EffectChoiceKind::RemoveCreatureCounters(1) {
            self.draw_many(player, 1);
        }
        self.run_program();
    }
}
