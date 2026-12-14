//! Real nonmana source quantities and untargeted resolution counter costs.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ActivatedAbility {
    /// Count the remaining counters after reserving separate declared costs.
    pub(super) fn all_source_counter_payment(
        &self,
        payment: &Counters,
        available: CounterAmounts<'_>,
    ) -> Option<(CounterKind, u64)> {
        let kind = self.all_source_counter_cost()?;
        let loyalty = if kind == CounterKind::Loyalty {
            self.cost
                .loyalty
                .filter(|change| *change < 0)
                .map_or(0, |change| u64::from(change.unsigned_abs()))
        } else {
            0
        };
        let amount = available
            .get(kind)
            .saturating_sub(payment.get(kind))
            .saturating_sub(loyalty);
        Some((kind, amount))
    }

    pub(super) fn loyalty_target_value_base(&self) -> Option<TargetRule> {
        let spec = self.targets.single()?;
        if self.cost.loyalty == Some(0)
            && self.source_counter_cost() == Some(CounterKind::Loyalty)
            && spec.min == 1
            && spec.max == 1
            && let TargetRule::ManaValueExactly {
                base,
                amount: AmountValue::ChosenX,
                ..
            } = spec.rule
        {
            Some(*base)
        } else {
            None
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn source_counter_cost(&self) -> Option<CounterKind> {
        match self.kind {
            StackKind::ActivatedAbility { ability } => {
                self.source?.card.activation(ability).source_counter_cost()
            }
            _ => None,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// At most one amount per distinct eligible target mana value, even if the
    /// source has billions of loyalty counters. Preserve ordinary activation
    /// funding, including taxes and the exact counters reserved for payment.
    pub(super) fn loyalty_target_amounts(&self, a: &Announcement, base: TargetRule) -> Vec<u64> {
        let source = a.item.source.expect("loyalty activation source");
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
        values.sort_unstable();
        values.dedup();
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
    /// A compact u64 domain, independent of the mana-X grammar. Source tap and
    /// counter reservations remain owned by the enclosing announcement.
    pub fn source_counter_choice(&self) -> Option<SourceCounterChoiceView> {
        if !matches!(self.state.pending, Pending::SourceCounterAmount { .. }) {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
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
        let values = source
            .card
            .activation(ability)
            .loyalty_target_value_base()
            .map(|base| self.loyalty_target_amounts(a, base));
        let maximum = match &values {
            Some(values) => *values.last()?,
            None => self.counter_count(source.id, kind),
        };
        Some(SourceCounterChoiceView {
            source: source.object,
            kind,
            maximum,
            values,
        })
    }
    pub(super) fn choose_source_counter_amount(&mut self, amount: u64) {
        let kind = self.source_counter_choice().unwrap().kind;
        let a = self.state.announcing.as_mut().unwrap();
        a.counter_payment = Counters::of(kind, amount);
        let loyalty_ability = matches!(a.item.kind, StackKind::ActivatedAbility { ability }
            if a.item.source.expect("activated ability has a source").card.activation(ability).cost.loyalty.is_some());
        if kind == CounterKind::Loyalty && loyalty_ability {
            a.item.loyalty_x = Some(amount);
            a.item.x = u32::try_from(amount).ok();
        }
        a.item.source_counter_payment = Some(SourceCounterPaymentView {
            kind,
            amount,
            paid: false,
        });
        if loyalty_ability {
            let plan = self.target_spec(&self.state.announcing.as_ref().unwrap().item);
            self.state.announcing.as_mut().unwrap().plan = plan;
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
        let resolution = self.state.resolving.as_mut().unwrap();
        let kind = resolution.choice.take().unwrap().kind;
        debug_assert!(kind.resolution_counter_kinds().is_some());
        let player = resolution.item.controller;
        self.pay_counters(object.card, &Counters::of(counter, 1));
        if kind == EffectChoiceKind::RemoveCreatureCounters(1) {
            self.draw_many(player, 1);
        }
        self.run_program();
    }
}
