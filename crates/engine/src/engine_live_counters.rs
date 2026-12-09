//! Cold named counters live outside the hot, trivially cloned object array.
//! Rows are canonical by card slot and qualified by its exact incarnation.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct NamedCounterRow {
    object: ObjectRef,
    amounts: NamedCounters,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl NamedCounterRow {
    pub(super) fn count(&self, kind: CounterKind) -> u64 {
        self.amounts
            .0
            .binary_search_by_key(&kind, |(kind, _)| *kind)
            .map_or(0, |index| self.amounts.0[index].1)
    }
    pub(super) fn object(&self) -> ObjectRef {
        self.object
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<NamedCounterRow>>;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn amounts(rows: &Rows, object: ObjectRef, hot: InitialCounters) -> CounterAmounts<'_> {
    CounterAmounts {
        hot,
        named: rows.as_ref().and_then(|rows| {
            rows.binary_search_by_key(&object.card, |r| r.object.card)
                .ok()
                .and_then(|i| (rows[i].object == object).then_some(&rows[i].amounts))
        }),
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn set(rows: &mut Rows, object: ObjectRef, named: Option<Box<NamedCounters>>) {
    if rows.is_none() && named.is_none() {
        return;
    }
    let values = rows.get_or_insert_with(SharedVec::default);
    match values.binary_search_by_key(&object.card, |r| r.object.card) {
        Ok(i) => {
            if let Some(amounts) = named {
                values[i] = NamedCounterRow {
                    object,
                    amounts: *amounts,
                };
            } else {
                values.remove(i);
            }
        }
        Err(i) => {
            if let Some(amounts) = named {
                values.insert(
                    i,
                    NamedCounterRow {
                        object,
                        amounts: *amounts,
                    },
                );
            }
        }
    }
    if values.is_empty() {
        *rows = None;
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn same_storage(left: &Rows, right: &Rows) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(a), Some(b)) => a.ptr_eq(b),
        _ => false,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<NamedCounterRow>>()
            + rows.len() * std::mem::size_of::<NamedCounterRow>()
            + rows
                .iter()
                .map(|r| r.amounts.0.len() * std::mem::size_of::<(CounterKind, u64)>())
                .sum::<usize>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        amounts(
            &self.state.named_counters,
            self.object_ref(id),
            self.state.objects[id as usize].counters,
        )
    }
    /// Current counters of the exact live incarnation, in any zone.
    pub(super) fn counter_count(&self, id: CardId, kind: CounterKind) -> u64 {
        self.counter_amounts(id).get(kind)
    }
    pub(super) fn set_counters(&mut self, id: CardId, counters: Counters) {
        let before_time = self.counter_count(id, CounterKind::Time);
        let before_defense = self.counter_count(id, CounterKind::Defense);
        let before = self.counter_amounts(id).keyword_amounts();
        let after = CounterAmounts::from(&counters).keyword_amounts();
        let hot = counters.hot();
        if self.state.objects[id as usize].counters != hot {
            self.state.objects[id as usize].counters = hot;
        }
        let object = self.object_ref(id);
        if let Some(roles) = &mut self.state.roles {
            roles
                .basic_land_types
                .retain(|row| !row.expires_with(object, &counters));
        }
        set(&mut self.state.named_counters, object, counters.named);
        if before != after {
            keyword_counters::sync_effects(
                self.state.roles.get_or_insert_with(Default::default),
                object,
                before,
                after,
                None,
            );
        }
        if source_linked_effects::blighted_land_expired(self, object) {
            self.state
                .roles
                .as_mut()
                .unwrap()
                .forget_blighted_land(object);
            self.refresh_copy_grant_availability();
        }
        if before_time > 0 && self.counter_count(id, CounterKind::Time) == 0 {
            self.queue_suspend_cast(object);
        }
        if before_defense > 0 && self.counter_count(id, CounterKind::Defense) == 0 {
            self.queue_siege_defeat(object);
        }
    }
    pub(super) fn add_counter(&mut self, id: CardId, kind: CounterKind, amount: u64) {
        if amount == 0 {
            return;
        }
        let mut counters = self.counter_amounts(id).to_owned();
        counters.add(kind, amount);
        self.set_counters(id, counters);
    }
    /// Move only counters on the unchanged live source, never its departure LKI.
    pub(super) fn move_counters_from_source(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
        amount: AmountValue,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return;
        }
        let Some(target) = self
            .keyword_subjects(item, Subject::Targets)
            .first()
            .copied()
        else {
            return;
        };
        if target == source.id {
            return;
        }
        let amount = self
            .item_amount(amount, item)
            .min(u128::from(self.counter_count(source.id, kind))) as u64;
        if amount == 0 {
            return;
        }
        self.move_permanent_counters(
            source.object,
            self.object_ref(target),
            item.controller,
            kind,
            amount,
        );
    }
    /// Clear counters by instruction, as distinct from changing incarnation.
    pub(super) fn remove_all_counters(&mut self, id: CardId) {
        let amounts = self.counter_amounts(id);
        if self.on_battlefield(id) {
            let controller = self.state.objects[id as usize].controller;
            self.record_named_counter_removal(controller, amounts.named_mask());
        }
        self.set_counters(id, Counters::default());
    }

    pub(super) fn source_for_counter_payment(
        &self,
        item: &SpellView,
        kind: CounterKind,
        amount: u64,
    ) -> Option<CardId> {
        let source = item.source?;
        (self.on_battlefield(source.id)
            && self
                .source_counter_quantity_live(source.object, kind)
                .is_some_and(|count| count >= amount))
        .then_some(source.id)
    }

    pub(super) fn complete_optional_source_counters(&mut self, skip_to: usize) {
        let resolution = self.state.resolving.as_ref().unwrap();
        let Some(Instruction::MayPaySourceCounters { kind, amount, .. }) = resolution
            .program
            .get(resolution.pc.saturating_sub(1))
            .copied()
        else {
            return;
        };
        if let Some(source) = self.source_for_counter_payment(&resolution.item, kind, amount) {
            self.pay_counters(source, &Counters::of(kind, amount));
        } else {
            self.state.resolving.as_mut().unwrap().pc = skip_to;
        }
    }

    pub(super) fn pay_counters(&mut self, id: CardId, payment: &Counters) {
        if payment.is_empty() {
            return;
        }
        let mut counters = self.counter_amounts(id).to_owned();
        counters.pay(payment);
        if payment.named.is_some() && self.on_battlefield(id) {
            let controller = self.state.objects[id as usize].controller;
            self.record_named_counter_removal(
                controller,
                CounterAmounts::from(payment).named_mask(),
            );
        }
        self.set_counters(id, counters);
    }
}
