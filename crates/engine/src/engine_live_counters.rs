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
            .entries()
            .binary_search_by_key(&kind, |(kind, _)| *kind)
            .map_or(0, |index| self.amounts.entries()[index].1)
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

/// Look up a row in the current board or its funding overlay. Separate
/// snapshots still use `amounts` with their own immutable backing storage.
#[inline]
pub(super) fn in_world<'a, W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    rows: &'a Rows,
    id: CardId,
) -> CounterAmounts<'a> {
    // The hot counters and the incarnation belong to the same object,
    // including in a virtual payment world. Read that row once.
    let row = world.object(id);
    let named = if rows.is_some() {
        let object = ObjectRef {
            card: id,
            generation: row.generation,
        };
        ability_evaluation::named_counter_row(world, rows, object).map(|r| &r.amounts)
    } else {
        None
    };
    CounterAmounts {
        hot: row.counters,
        named,
    }
}

/// Look up named counters while visiting all bearers. Build once per pass,
/// leave ordinary battlefields with only hot counters allocation-free.
pub(super) struct Index<'a>(Vec<Option<&'a NamedCounterRow>>);
impl<'a> Index<'a> {
    pub(super) fn new(rows: &'a Rows, objects: usize) -> Self {
        let Some(rows) = rows else {
            return Self(Vec::new());
        };
        let mut slots = legality_work::table(None, objects);
        for row in rows {
            slots[row.object.card as usize] = Some(row);
        }
        Self(slots)
    }

    pub(super) fn amounts(&self, r: ObjectRef, hot: InitialCounters) -> CounterAmounts<'a> {
        CounterAmounts {
            hot,
            named: self
                .0
                .get(r.card as usize)
                .copied()
                .flatten()
                .filter(|row| row.object == r)
                .map(|row| &row.amounts),
        }
    }
}

/// Visit exact current bearers in object order. Named counters need not scan
/// unrelated objects or visit them once per rule that reads the counter.
pub(super) fn permanents_with_counter<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    kind: CounterKind,
) -> impl Iterator<Item = ObjectRef> + '_ {
    let named = kind.is_named().then(|| {
        legality_work::rows(world.named_counter_rows())
            .iter()
            .filter_map(move |row| {
                let reference = row.object();
                let object = world.object(reference.card);
                (object.zone == Zone::Battlefield
                    && object.controller == controller
                    && world.reference(reference.card) == reference
                    && row.count(kind) != 0)
                    .then_some(reference)
            })
    });
    let hot = (!kind.is_named()).then(|| {
        (0..world.game().state.objects.len()).filter_map(move |index| {
            let id = index as CardId;
            let object = world.object(id);
            (object.zone == Zone::Battlefield
                && object.controller == controller
                && (CounterAmounts {
                    hot: object.counters,
                    named: None,
                })
                .get(kind)
                    != 0)
                .then(|| world.reference(id))
        })
    });
    named.into_iter().flatten().chain(hot.into_iter().flatten())
}

/// A removal never creates a named counter row. Compact all affected
/// rows together, preserving canonical order and exact incarnations.
pub(super) fn apply_removals(rows: &mut Rows, updated: &mut [Option<(ObjectRef, Counters)>]) {
    let Some(values) = rows.as_mut() else {
        return;
    };
    values.retain_mut(|row| {
        let Some((r, _)) = &updated[row.object.card as usize] else {
            return true;
        };
        if *r != row.object {
            return true;
        }
        let (_, counters) = updated[row.object.card as usize]
            .take()
            .or_rollback("apply removals");
        if let Some(named) = counters.into_named() {
            row.amounts = *named;
            true
        } else {
            false
        }
    });
    if values.is_empty() {
        *rows = None;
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
                .map(|r| std::mem::size_of_val(r.amounts.entries()))
                .sum::<usize>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        in_world(self, &self.state.named_counters, id)
    }
    /// Current counters of the exact live incarnation, in any zone.
    pub(super) fn counter_count(&self, id: CardId, kind: CounterKind) -> u64 {
        self.counter_amounts(id).get(kind)
    }
    pub(super) fn set_counters(&mut self, id: CardId, counters: Counters) {
        let finished_countdowns =
            self.exile_countdowns_reaching_zero(self.object_ref(id), &counters);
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
        set(
            &mut self.state.named_counters,
            object,
            counters.into_named(),
        );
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
                .or_rollback("active roles")
                .forget_blighted_land(object);
            self.refresh_copy_grant_availability();
        }
        for grant in finished_countdowns {
            self.queue_exile_counter_cast(grant);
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
            .permanent_subjects(item, Subject::Targets)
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
            Counters::of(kind, amount),
        );
    }

    pub(super) fn move_counter_between_targets(
        &mut self,
        item: &SpellView,
        from: u16,
        to: u16,
        kind: CounterKind,
    ) {
        let permanent = |group| {
            item.targets.iter().find_map(|bound| {
                let object = bound.object?;
                (bound.group == group
                    && self.on_battlefield(object.card)
                    && self.same_target_object(*bound))
                .then_some(object)
            })
        };
        if let (Some(source), Some(recipient)) = (permanent(from), permanent(to))
            && source != recipient
            && self.counter_count(source.card, kind) != 0
        {
            self.move_permanent_counters(source, recipient, item.controller, Counters::of(kind, 1));
        }
    }

    pub(super) fn move_source_counter_inventory(&mut self, item: &SpellView) {
        let (Some(source), Some(target)) = (
            self.resolution_counter_subject(item, Subject::Source),
            self.resolution_counter_subject(item, Subject::Targets),
        ) else {
            return;
        };
        let counters = self.counter_amounts(source.card);
        if source != target && counters.has_any() {
            self.move_permanent_counters(source, target, item.controller, counters.to_owned());
        }
    }

    pub(super) fn put_random_missing_counter(&mut self, item: &SpellView, kinds: &[CounterKind]) {
        let Some(source) = self.resolution_counter_subject(item, Subject::Source) else {
            return;
        };
        let missing = kinds
            .iter()
            .filter(|&&kind| self.counter_count(source.card, kind) == 0)
            .fold(0u128, |mask, kind| mask | kind.history_bit());
        let count = missing.count_ones();
        if count == 0 {
            return;
        }
        let index = if count == 1 {
            0
        } else {
            self.state.rng.below(u64::from(count)) as usize
        };
        let kind = CounterKind::ALL
            .into_iter()
            .filter(|kind| missing & kind.history_bit() != 0)
            .nth(index)
            .or_rollback("a missing counter kind was selected");
        self.effect_counter_by(
            source.card,
            kind,
            1,
            item.controller,
            replacements::ResumeMode::Program,
        );
    }
    /// Remove a kind from the exact battlefield source and return the amount removed.
    pub(super) fn remove_all_source_counters(
        &mut self,
        item: &SpellView,
        kind: CounterKind,
    ) -> u64 {
        let Some(source) = item.source else {
            return 0;
        };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return 0;
        }
        let before = self.counter_count(source.id, kind);
        self.pay_counters(source.id, &Counters::of(kind, before));
        before - self.counter_count(source.id, kind)
    }

    /// Clear counters by instruction, as distinct from changing incarnation.
    pub(super) fn remove_all_counters(&mut self, id: CardId) {
        let amounts = self.counter_amounts(id);
        let loyalty = amounts.get(CounterKind::Loyalty);
        if self.on_battlefield(id) {
            let controller = self.state.objects[id as usize].controller;
            self.record_named_counter_removal(controller, amounts.named_mask());
        }
        self.set_counters(id, Counters::default());
        if loyalty != 0 {
            self.self_loyalty_counters_removed(self.object_ref(id), loyalty);
        }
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

    pub(super) fn offer_existing_counter_kind(&mut self, item: &SpellView) -> bool {
        let [bound] = item.targets.as_slice() else {
            return false;
        };
        let target = match (bound.target, bound.object) {
            (Target::Player(player), _) => CounterRecipient::Player(player),
            (Target::Card(_), Some(object)) => CounterRecipient::Permanent(object),
            _ => return false,
        };
        if !self.visit_existing_counter_kinds(target, None, &mut |_| true) {
            return false;
        }
        self.state.pending = Pending::TargetExistingCounterKindToPut {
            player: item.controller,
            target,
        };
        true
    }

    pub(super) fn visit_existing_counter_kinds(
        &self,
        target: CounterRecipient,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        match target {
            CounterRecipient::Permanent(object)
                if self.on_battlefield(object.card) && self.object_ref(object.card) == object =>
            {
                let mut visit = |counter| {
                    self.counter_count(object.card, counter) != 0
                        && emit(Action::ChooseTargetExistingCounterKindToPut { counter })
                };
                match proposed {
                    Some(Action::ChooseTargetExistingCounterKindToPut { counter }) => {
                        visit(*counter)
                    }
                    Some(_) => false,
                    None => CounterKind::ALL.into_iter().any(visit),
                }
            }
            CounterRecipient::Player(player) => {
                let mut visit = |counter| {
                    self.state.players[player.index()].player_counter(counter) != 0
                        && emit(Action::SelectTargetPlayerCounter { counter })
                };
                match proposed {
                    Some(Action::SelectTargetPlayerCounter { counter }) => visit(*counter),
                    Some(_) => false,
                    None => crate::cards::PlayerCounterKind::ALL.into_iter().any(visit),
                }
            }
            _ => false,
        }
    }

    pub fn player_counter_choice(&self) -> Option<PlayerCounterChoiceView> {
        let Pending::PlayerCounterAmount { kind, maximum, .. } = self.state.pending else {
            return None;
        };
        Some(PlayerCounterChoiceView { kind, maximum })
    }

    pub(super) fn complete_variable_player_counter_payment(&mut self, amount: u64) {
        let Pending::PlayerCounterAmount {
            player,
            kind,
            skip_to,
            ..
        } = self.state.pending
        else {
            unreachable!("variable player-counter payment");
        };
        if amount == 0 {
            self.state.active_resolution_mut().pc = skip_to;
        } else {
            let cost = crate::cards::PlayerCounterCost { kind, amount };
            assert!(self.state.players[player.index()].try_pay_counter_cost(cost));
            self.state.active_resolution_mut().paid_player_counters = amount;
        }
        self.run_program();
    }

    pub(super) fn scaled_player_counter_cost(
        &self,
        item: &SpellView,
        kind: crate::cards::PlayerCounterKind,
        amount: AmountValue,
    ) -> Option<crate::cards::PlayerCounterCost> {
        Some(crate::cards::PlayerCounterCost {
            kind,
            amount: u64::try_from(self.item_amount(amount, item)).ok()?,
        })
    }

    pub(super) fn complete_optional_player_counters(&mut self, skip_to: usize) {
        let resolution = self.state.active_resolution();
        let payer = resolution.item.controller;
        match resolution
            .program
            .get(resolution.pc.saturating_sub(1))
            .copied()
        {
            Some(Instruction::MayPayPlayerCounters { cost, .. }) => {
                if !self.state.players[payer.index()].try_pay_counter_cost(cost) {
                    self.state.active_resolution_mut().pc = skip_to;
                }
            }
            Some(Instruction::MayPayScaledPlayerCounters { kind, amount, .. }) => {
                let cost = self.scaled_player_counter_cost(&resolution.item, kind, amount);
                if let Some(cost) = cost
                    .filter(|&cost| self.state.players[payer.index()].try_pay_counter_cost(cost))
                {
                    self.state.active_resolution_mut().paid_player_counters = cost.amount;
                } else {
                    self.state.active_resolution_mut().pc = skip_to;
                }
            }
            _ => {}
        }
    }

    pub(super) fn complete_optional_source_counters(&mut self, skip_to: usize) {
        let resolution = self.state.active_resolution();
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
            self.state.active_resolution_mut().pc = skip_to;
        }
    }

    pub(super) fn pay_counters(&mut self, id: CardId, payment: &Counters) {
        if payment.is_empty() {
            return;
        }
        let mut counters = self.counter_amounts(id).to_owned();
        counters
            .pay(payment)
            .or_rollback("counter payment exceeds available counters");
        let paid = CounterAmounts::from(payment);
        if paid.named.is_some() && self.on_battlefield(id) {
            let controller = self.state.objects[id as usize].controller;
            self.record_named_counter_removal(controller, paid.named_mask());
        }
        self.set_counters(id, counters);
        let loyalty = paid.get(CounterKind::Loyalty);
        if loyalty != 0 {
            self.self_loyalty_counters_removed(self.object_ref(id), loyalty);
        }
    }
}

// All choices belong to one resolving effect. No counter changes until the
// controller has chosen an operation for every kind present at resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CounterAdjustments {
    kinds: u128,
    remaining: u128,
    additions: u128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CounterAdjustments {
    pub(super) fn next(&self) -> Option<CounterKind> {
        CounterKind::ALL
            .into_iter()
            .find(|kind| self.remaining & kind.history_bit() != 0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn begin_target_counter_adjustments(&mut self, item: &SpellView) -> bool {
        let Some(target) = item.targets.iter().find_map(|bound| {
            bound.object.filter(|object| {
                self.same_target_object(*bound) && self.on_battlefield(object.card)
            })
        }) else {
            return false;
        };
        let amounts = self.counter_amounts(target.card);
        let kinds = CounterKind::ALL
            .into_iter()
            .filter(|kind| amounts.get(*kind) > 0)
            .fold(0, |mask, kind| mask | kind.history_bit());
        if kinds == 0 {
            return false;
        }
        self.state.pending = Pending::AdjustTargetCounters {
            player: item.controller,
            target,
            choices: Box::new(CounterAdjustments {
                kinds,
                remaining: kinds,
                additions: 0,
            }),
        };
        true
    }

    pub(super) fn choose_target_counter_adjustment(
        &mut self,
        target: ObjectRef,
        kind: CounterKind,
        add: bool,
    ) {
        let Pending::AdjustTargetCounters { choices, .. } = &mut self.state.pending else {
            unreachable!()
        };
        choices.remaining &= !kind.history_bit();
        if add {
            choices.additions |= kind.history_bit();
        }
        if choices.remaining != 0 {
            return;
        }
        let mut remove = Counters::default();
        let mut place = Counters::default();
        for kind in CounterKind::ALL {
            if choices.kinds & kind.history_bit() != 0 {
                if choices.additions & kind.history_bit() != 0 {
                    place.set(kind, 1);
                } else {
                    remove.set(kind, 1);
                }
            }
        }
        self.pay_counters(target.card, &remove);
        self.effect_counters(vec![(target, place)], replacements::ResumeMode::Program);
        self.run_program();
    }
}
