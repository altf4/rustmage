//! Independent owned chronology for rule-layer hand-size setters.
use super::*;
use crate::cards::StaticAbilityFragment as F;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HandSizeSourceView {
    pub source: ObjectRef,
    pub timestamp: u64,
    /// The value of this setter before considering availability or other setters.
    /// None denotes no limit for a setter or no assigned value for an adjustment.
    pub maximum: Option<u64>,
    /// Signed modifier rather than an assignment to the maximum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjustment: Option<i16>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HandSizeTimelineView {
    pub sources: Vec<HandSizeSourceView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<LinkedHandSizeView>,
    pub lasting: [Option<u64>; 2],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reductions: Vec<HandSizeReductionView>,
    pub until_next_turn: [Option<u64>; 2],
    pub maximum: [Option<usize>; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HandSizeReductionView {
    pub player: Player,
    pub timestamp: u64,
    pub amount: u16,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LinkedHandSizeView {
    pub source: ObjectRef,
    pub player: Player,
    pub timestamp: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LinkedHandSizeView {
    pub(super) fn active(self, object: &Object) -> bool {
        object.zone == Zone::Battlefield
            && object.generation == self.source.generation
            && object.controller == self.player
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HandSizeSetting {
    Unlimited,
    UnlimitedBoth,
    Fixed(u16),
    SourceCounters(CounterKind),
    Adjustment { opponent: bool, amount: i16 },
    OpponentGraveyardTypes { base: u16, minimum: u16 },
}
impl HandSizeSetting {
    fn from_fragment(fragment: &F) -> Option<Self> {
        match *fragment {
            F::NoMaximumHandSize => Some(Self::Unlimited),
            F::PlayersNoMaximumHandSize => Some(Self::UnlimitedBoth),
            F::MaximumHandSize(n) => Some(Self::Fixed(n)),
            F::MaximumHandSizeBySourceCounters(kind) => Some(Self::SourceCounters(kind)),
            F::AdjustMaximumHandSize { opponent, amount } => {
                Some(Self::Adjustment { opponent, amount })
            }
            F::OpponentMaximumHandSizeByGraveyardTypes { base, minimum } => {
                Some(Self::OpponentGraveyardTypes { base, minimum })
            }
            _ => None,
        }
    }
    fn finite(self) -> bool {
        !matches!(self, Self::Unlimited | Self::UnlimitedBoth)
    }
    fn affects(self, controller: Player, player: Player) -> bool {
        match self {
            Self::OpponentGraveyardTypes { .. } => player == controller.other(),
            Self::Unlimited | Self::Fixed(_) | Self::SourceCounters(_) => player == controller,
            Self::UnlimitedBoth => true,
            Self::Adjustment { opponent, .. } => (player != controller) == opponent,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HandSizeSource {
    pub source: ObjectRef,
    pub timestamp: u64,
    setting: HandSizeSetting,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct HandSizeState {
    clock: u64,
    pub deferred: bool,
    pub sources: legality_work::Rows<HandSizeSource>,
    pub linked: legality_work::Rows<LinkedHandSizeView>,
    pub lasting: [Option<u64>; 2],
    pub reductions: legality_work::Rows<HandSizeReductionView>,
    pub until_next_turn: [Option<u64>; 2],
    finite_participated: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl HandSizeState {
    fn next(&mut self) -> u64 {
        if self.deferred {
            return 0;
        }
        self.clock = self
            .clock
            .checked_add(1)
            .capacity("hand-size timestamps exhausted");
        self.clock
    }
    pub(super) fn register(&mut self, source: ObjectRef, card: Card) {
        if self.sources.iter().any(|v| v.source == source) {
            return;
        }
        if let Some(setting) = card.hand_size_setting() {
            let timestamp = self.next();
            self.insert(source, timestamp, setting);
        }
    }
    pub(super) fn register_at(&mut self, source: ObjectRef, card: Card, timestamp: u64) {
        if let Some(setting) = card.hand_size_setting() {
            self.insert(source, timestamp, setting);
        }
    }
    fn insert(&mut self, source: ObjectRef, timestamp: u64, setting: HandSizeSetting) {
        self.finite_participated |= setting.finite();
        self.sources.push(HandSizeSource {
            source,
            timestamp,
            setting,
        });
        // Physical entry order and chosen timestamp order are independent.
        linear::order(&mut self.sources, |r| linear::identity(Some(r.source)));
    }
    pub(super) fn assign(&mut self, source: ObjectRef) {
        if self.sources.iter().any(|v| v.source == source) {
            let timestamp = self.next();
            for row in &mut self.sources {
                if row.source == source {
                    row.timestamp = timestamp;
                }
            }
        }
    }
    pub(super) fn forget(&mut self, source: ObjectRef) {
        self.sources.retain(|v| v.source != source);
    }
    pub(super) fn end_linked(&mut self, sources: &[ObjectRef]) {
        self.linked.retain(|row| !sources.contains(&row.source));
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.sources.len() * std::mem::size_of::<HandSizeSource>()
            + self.linked.len() * std::mem::size_of::<LinkedHandSizeView>()
            + self.reductions.len() * std::mem::size_of::<HandSizeReductionView>()
    }
}
pub(super) trait HandSizeCard {
    fn hand_size_setting(self) -> Option<HandSizeSetting>;
    fn has_finite_hand_size_setting(self) -> bool;
}

impl HandSizeCard for Card {
    fn hand_size_setting(self) -> Option<HandSizeSetting> {
        self.static_fragments()
            .find_map(HandSizeSetting::from_fragment)
    }
    fn has_finite_hand_size_setting(self) -> bool {
        self.hand_size_setting()
            .is_some_and(HandSizeSetting::finite)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn new_copy_hand_timestamp(&mut self, card: Card) -> Option<u64> {
        let setting = card.hand_size_setting()?;
        let state = self.state.hand_size.get_or_insert_default();
        state.finite_participated |= setting.finite();
        Some(state.next())
    }
    pub(super) fn register_hand_size_source(&mut self, id: CardId) {
        let card = self.state.objects[id as usize].card;
        if card.hand_size_setting().is_some() {
            let source = self.object_ref(id);
            self.state
                .hand_size
                .get_or_insert_default()
                .register(source, card);
        }
    }
    pub(super) fn forget_hand_size_source(&mut self, source: ObjectRef) {
        if let Some(s) = &mut self.state.hand_size {
            s.forget(source);
        }
    }
    pub(super) fn retimestamp_hand_size_source(&mut self, source: ObjectRef) {
        // Copy-aware object retimestamps update every retained layer together
        // through assign_static_source_timestamp, including this independent clock.
        if self.temporary_copy_row(source).is_some() {
            return;
        }
        if let Some(s) = &mut self.state.hand_size {
            s.assign(source);
        }
    }
    pub(super) fn reduce_maximum_hand_size(&mut self, player: Player, amount: u16) {
        if amount == 0 {
            return;
        }
        let state = self.state.hand_size.get_or_insert_default();
        // With no intervening setter, two reductions for this player commute
        // and can never be separated by an older setter becoming active again.
        if let Some(last) = state.reductions.last_mut()
            && last.player == player
            && last.timestamp == state.clock
        {
            last.amount = last.amount.saturating_add(amount);
            return;
        }
        let timestamp = state.next();
        state.reductions.push(HandSizeReductionView {
            player,
            timestamp,
            amount,
        });
    }
    pub(super) fn grant_no_maximum_hand_size(&mut self, player: Player) {
        self.state.players[player.index()].no_maximum_hand_size = true;
        let s = self.state.hand_size.get_or_insert_default();
        let timestamp = s.next();
        s.lasting[player.index()] = Some(timestamp);
    }
    pub(super) fn grant_no_maximum_hand_size_until_next_turn(&mut self, player: Player) {
        let s = self.state.hand_size.get_or_insert_default();
        let timestamp = s.next();
        s.until_next_turn[player.index()] = Some(timestamp);
    }
    pub(super) fn grant_no_maximum_hand_size_while_source_controlled(&mut self, item: &SpellView) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        let object = &self.state.objects[source.card as usize];
        if object.zone != Zone::Battlefield
            || object.generation != source.generation
            || object.controller != item.controller
        {
            return;
        }
        let state = self.state.hand_size.get_or_insert_default();
        let timestamp = state.next();
        // An earlier grant from the same incarnation has the same endpoint,
        // and a new unlimited setter necessarily supersedes it.
        state.end_linked(&[source]);
        state.linked.push(LinkedHandSizeView {
            source,
            player: item.controller,
            timestamp,
        });
    }
    pub(super) fn end_linked_hand_size_effects(&mut self, sources: &[ObjectRef]) {
        if let Some(state) = &mut self.state.hand_size {
            state.end_linked(sources);
        }
    }
    pub(super) fn expire_next_turn_hand_size(&mut self, player: Player) {
        if let Some(s) = &mut self.state.hand_size {
            s.until_next_turn[player.index()] = None;
        }
    }
    pub(super) fn maximum_hand_size(&self, player: Player) -> Option<usize> {
        let Some(s) = &self.state.hand_size else {
            return Some(7);
        };
        debug_assert_eq!(
            s.lasting[player.index()].is_some(),
            self.state.players[player.index()].no_maximum_hand_size
        );
        let mut result = s.lasting[player.index()]
            .into_iter()
            .chain(s.until_next_turn[player.index()])
            .chain(s.linked.iter().filter_map(|row| {
                (row.player == player && row.active(&self.state.objects[row.source.card as usize]))
                    .then_some(row.timestamp)
            }))
            .max()
            .map_or((0, Some(7)), |t| (t, None));
        let active = |row: &HandSizeSource| {
            let id = row.source.card;
            let controller = self.state.objects[id as usize].controller;
            if !row.setting.affects(controller, player)
                || !(self.on_battlefield(id)
                    || self.state.objects[id as usize].zone == Zone::Command
                        && self.state.objects[id as usize].card.is_emblem())
                || self.object_ref(id) != row.source
                || !self.continuous_fragment_available(id, |fragment| {
                    HandSizeSetting::from_fragment(fragment) == Some(row.setting)
                })
            {
                return None;
            }
            Some(controller)
        };
        for row in &s.sources {
            if row.timestamp < result.0 || matches!(row.setting, HandSizeSetting::Adjustment { .. })
            {
                continue;
            }
            let Some(controller) = active(row) else {
                continue;
            };
            let (maximum, applies) = self.hand_size_assignment(row, controller);
            if applies {
                result = (row.timestamp, maximum);
            }
        }
        result.1.map(|base| {
            // Only modifiers after the latest active assignment can contribute.
            // Sum signed changes before flooring so that opposing changes commute.
            let mut size = i128::from(base);
            for row in &s.sources {
                if row.timestamp > result.0
                    && let HandSizeSetting::Adjustment { amount, .. } = row.setting
                    && active(row).is_some()
                {
                    size += i128::from(amount);
                }
            }
            for row in &s.reductions {
                if row.player == player && row.timestamp > result.0 {
                    size -= i128::from(row.amount);
                }
            }
            usize::try_from(size.max(0)).capacity("maximum hand size exhausted")
        })
    }
    fn hand_size_assignment(
        &self,
        row: &HandSizeSource,
        controller: Player,
    ) -> (Option<u64>, bool) {
        match row.setting {
            HandSizeSetting::Unlimited | HandSizeSetting::UnlimitedBoth => (None, true),
            HandSizeSetting::Fixed(maximum) => (Some(u64::from(maximum)), true),
            HandSizeSetting::SourceCounters(kind) => {
                let count = self.counter_count(row.source.card, kind);
                (Some(count), true)
            }
            HandSizeSetting::Adjustment { .. } => (None, false),
            HandSizeSetting::OpponentGraveyardTypes { base, minimum } => {
                let count = self.stat_value(
                    StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    row.source,
                    controller,
                );
                let count = u16::try_from(count).capacity("card type count exhausted");
                (
                    Some(u64::from(base.saturating_sub(count))),
                    count >= minimum,
                )
            }
        }
    }
    pub(super) fn above_hand_limit(&self, player: Player, selected: usize) -> bool {
        self.maximum_hand_size(player)
            .is_some_and(|n| self.hand_count(player) - selected > n)
    }
    pub(super) fn hand_size_timeline(&self) -> Option<HandSizeTimelineView> {
        let s = self.state.hand_size.as_ref()?;
        // Expose the linked source even if all currently participating setters
        // agree. Its exact control condition distinguishes it from other grants.
        (s.finite_participated || !s.linked.is_empty() || !s.reductions.is_empty()).then(|| {
            HandSizeTimelineView {
                sources: s
                    .sources
                    .iter()
                    .map(|row| {
                        let controller = self.state.objects[row.source.card as usize].controller;
                        let (maximum, _) = self.hand_size_assignment(row, controller);
                        HandSizeSourceView {
                            source: row.source,
                            timestamp: row.timestamp,
                            maximum,
                            adjustment: match row.setting {
                                HandSizeSetting::Adjustment { amount, .. } => Some(amount),
                                _ => None,
                            },
                        }
                    })
                    .collect(),
                linked: s.linked.to_vec(),
                reductions: s.reductions.to_vec(),
                lasting: s.lasting,
                until_next_turn: s.until_next_turn,
                maximum: [
                    self.maximum_hand_size(Player::P0),
                    self.maximum_hand_size(Player::P1),
                ],
            }
        })
    }
    pub(super) fn hand_entry_order(batch: &entries::EntryBatch, active: Player) -> Vec<usize> {
        Self::hand_entry_order_for(&batch.moves, &batch.timestamp_order, active)
    }
    pub(super) fn hand_entry_order_for(
        moves: &[entries::EntryMove],
        order: &[usize],
        active: Player,
    ) -> Vec<usize> {
        let has_finite = moves
            .iter()
            .any(|m| Self::hand_entry(m) && m.before.card.has_finite_hand_size_setting());
        if has_finite {
            return order
                .iter()
                .copied()
                .filter(|&i| Self::hand_entry(&moves[i]))
                .collect();
        }
        // Equal infinity setters commute; no additional old-game choice is needed.
        let mut ids: Vec<_> = moves
            .iter()
            .enumerate()
            .filter_map(|(i, m)| Self::hand_entry(m).then_some(i))
            .collect();
        let mut position = legality_work::table(usize::MAX, moves.len());
        for (index, &id) in order.iter().enumerate() {
            position[id] = index;
        }
        // IDs are already in arena order. A stable pass preserves tied entries.
        linear::order(&mut ids, |&i| {
            (u128::from(moves[i].controller != active) << 64) | position[i] as u128
        });
        ids
    }
    pub(super) fn hand_entry(m: &entries::EntryMove) -> bool {
        !m.skipped
            && m.destination == Zone::Battlefield
            && m.before.zone != Zone::Battlefield
            && m.before.card.hand_size_setting().is_some()
    }
}
