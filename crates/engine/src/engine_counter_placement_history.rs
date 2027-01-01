//! Public exact-object placement events for this turn; removals preserve history.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CounterPlacementHistoryView {
    pub object: ObjectRef,
    pub placed_by: Player,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plus_one: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lore: bool,
    /// The recipient was a creature when at least one counter was placed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub on_creature: bool,
    /// Both facts apply to the same placement, even if this object changed type later.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plus_one_on_creature: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl std::hash::Hash for CounterPlacementHistoryView {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (
            self.object,
            self.placed_by.index(),
            self.plus_one,
            self.lore,
            self.on_creature,
            self.plus_one_on_creature,
        )
            .hash(state);
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<CounterPlacementHistoryView>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |r| {
        std::mem::size_of::<Vec<CounterPlacementHistoryView>>()
            + r.len() * std::mem::size_of::<CounterPlacementHistoryView>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn record(
    rows: &mut Rows,
    object: ObjectRef,
    placed_by: Player,
    plus_one: bool,
    lore: bool,
    on_creature: bool,
) {
    if let Some(index) = rows.as_ref().and_then(|r| {
        r.iter()
            .position(|row| row.object == object && row.placed_by == placed_by)
    }) {
        let prior = rows.as_ref().or_rollback("rows")[index];
        if (plus_one && !prior.plus_one)
            || (lore && !prior.lore)
            || (on_creature && !prior.on_creature)
            || (plus_one && on_creature && !prior.plus_one_on_creature)
        {
            let row = &mut rows.as_mut().or_rollback("rows")[index];
            row.plus_one |= plus_one;
            row.lore |= lore;
            row.on_creature |= on_creature;
            row.plus_one_on_creature |= plus_one && on_creature;
        }
        return;
    }
    rows.get_or_insert_default()
        .push(CounterPlacementHistoryView {
            object,
            placed_by,
            plus_one,
            lore,
            on_creature,
            plus_one_on_creature: plus_one && on_creature,
        });
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn placed_on_creature(rows: &Rows, player: Player) -> bool {
    rows.as_ref().is_some_and(|rows| {
        rows.iter()
            .any(|row| row.placed_by == player && row.on_creature)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn mark_creature_entry(rows: &mut Rows, object: ObjectRef) {
    if rows.as_ref().is_some_and(|rows| {
        rows.iter()
            .any(|row| row.object == object && !row.on_creature)
    }) {
        for row in rows
            .as_mut()
            .or_rollback("rows")
            .iter_mut()
            .filter(|row| row.object == object)
        {
            row.on_creature = true;
            row.plus_one_on_creature |= row.plus_one;
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn any_placed(rows: &Rows, object: ObjectRef, player: Player) -> bool {
    rows.as_ref().is_some_and(|r| {
        r.iter()
            .any(|row| row.object == object && row.placed_by == player)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn any_player_placed(rows: &Rows, object: ObjectRef) -> bool {
    rows.as_ref()
        .is_some_and(|rows| rows.iter().any(|row| row.object == object))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn plus_one_placed(rows: &Rows, object: ObjectRef, player: Player) -> bool {
    rows.as_ref().is_some_and(|r| {
        r.iter()
            .any(|row| row.object == object && row.placed_by == player && row.plus_one)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn lore_placed(rows: &Rows, object: ObjectRef, player: Player) -> bool {
    rows.as_ref().is_some_and(|r| {
        r.iter()
            .any(|row| row.object == object && row.placed_by == player && row.lore)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn record_counter_kind_placement(
        &mut self,
        object: ObjectRef,
        kind: CounterKind,
    ) -> bool {
        if self
            .state
            .first_counter_kind_events
            .as_ref()
            .is_some_and(|rows| rows.contains(&(object, kind)))
        {
            return false;
        }
        self.state
            .first_counter_kind_events
            .get_or_insert_default()
            .push((object, kind));
        true
    }

    /// Record the recipient history and report whether the placer controls a creature recipient.
    pub(super) fn record_counter_placement(
        &mut self,
        object: ObjectRef,
        placed_by: Player,
        plus_one: bool,
        lore: bool,
    ) -> bool {
        let controller = self.state.objects[object.card as usize].controller;
        if plus_one {
            self.record_plus_one_counter_recipient(controller);
        }
        let on_creature = self.is_creature(object.card);
        record(
            &mut self.state.counter_placement_history,
            object,
            placed_by,
            plus_one,
            lore,
            on_creature,
        );
        on_creature && controller == placed_by
    }

    /// Count each actual quantity once even when a batch pre-recorded its recipient.
    pub(super) fn record_committed_counter_placement(
        &mut self,
        object: ObjectRef,
        placed_by: Player,
        plus_one: u64,
        lore: bool,
    ) {
        let controlled_creature =
            self.record_counter_placement(object, placed_by, plus_one > 0, lore);
        if plus_one > 0 && controlled_creature {
            self.record_plus_one_counters_put_on_controlled_creature(placed_by, plus_one);
        }
    }

    pub(super) fn put_counter_on_source_this_turn(
        &self,
        object: ObjectRef,
        player: Player,
    ) -> bool {
        any_placed(&self.state.counter_placement_history, object, player)
    }
}

/// Register who placed each kind before the entry batch emits triggers.
/// A replaced Tribute of zero must not produce a placement history row.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn record_entry(
    rows: &mut Rows,
    object: ObjectRef,
    controller: Player,
    counters: &super::Counters,
    tribute: Option<super::tribute::Outcome>,
    on_creature: bool,
) {
    let opponent = match tribute {
        Some(super::tribute::Outcome::Paid(n)) if n > 0 => {
            record(rows, object, controller.other(), true, false, on_creature);
            n
        }
        _ => 0,
    };
    if opponent == 0 || counters.total() > u128::from(opponent) {
        record(
            rows,
            object,
            controller,
            counters.plus_one > opponent,
            counters.lore > 0,
            on_creature,
        );
    }
}
