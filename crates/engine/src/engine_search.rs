//! Private qualified searches, owned selections, and exact successful entry results.
use super::*;
use crate::SearchDestination;
use crate::cards::StaticAbilityFragment;

#[cfg(feature = "test-support")]
thread_local! {
    static SEARCH_WINDOW_WORK: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

#[cfg(feature = "test-support")]
impl Game {
    /// Counts restricted windows captured and frozen candidates visited.
    pub fn take_library_search_window_work() -> (usize, usize) {
        SEARCH_WINDOW_WORK.replace((0, 0))
    }
}

/// Exact eligible library objects at the start of one search. Other views
/// and selections in the same resolution do not change this receipt.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LibrarySearchWindow {
    owner: Player,
    cards: [Option<ObjectRef>; 4],
}

pub(super) fn is_library_only_search(instruction: Instruction) -> bool {
    matches!(
        instruction,
        Instruction::SearchFor { .. }
            | Instruction::SearchTargetPlayerMovedCount(_)
            | Instruction::SearchWithoutShuffle(_)
            | Instruction::SearchScaled { .. }
            | Instruction::SearchTwoQualitiesToHand(_)
            | Instruction::SearchDamageReceived(_)
            | Instruction::SearchDifferentNames(_)
            | Instruction::SearchDifferentNamesWithoutShuffle(_)
            | Instruction::SearchDifferentNamesChosenX(_)
            | Instruction::SearchDistinctColors { .. }
            | Instruction::SearchDistinctPowers(_)
            | Instruction::SearchCreaturesUpToChosenX(_)
            | Instruction::SearchKindsUpToChosenX(_)
            | Instruction::SearchCreatureBelowDepartureManaValueTapped
            | Instruction::SearchCreatureBelowCastManaValue
            | Instruction::SearchSharingSourceColor { .. }
            | Instruction::SearchExactManaValueToHand(_)
            | Instruction::SearchCreatureExactManaValueWithoutShuffle(_)
            | Instruction::SearchCreatureExactManaValueToBattlefield(_)
            | Instruction::SearchCreatureManaValue { .. }
            | Instruction::SearchKindsAtMostManaValue { .. }
            | Instruction::SearchColorsAtMostManaValue { .. }
            | Instruction::SearchCreatureWithMoreColorsThanSacrificed(_)
            | Instruction::SearchCreatureWithTargetName(_)
            | Instruction::SearchSacrificedManaValue { .. }
            | Instruction::SearchSacrificedManaValueAtMost { .. }
            | Instruction::SearchSacrificedManaValueWithEntryCounters { .. }
            | Instruction::SearchSacrificedCreatureTypeAndManaValue { .. }
            | Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue
            | Instruction::SearchWithEntryCounters { .. }
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SearchResult {
    pub revealed: Box<[ObjectRef]>,
    pub origin: Option<ObjectRef>,
    /// Mana value before the first selected library card moves.
    pub found_mana_value: Option<u64>,
    pub found_legendary: bool,
    pub found_kinds: u16,
    pub entered: Option<ObjectRef>,
    pub entered_controller: Option<Player>,
    pub exiled: Option<ObjectRef>,
    pub put_in_hand: bool,
    pub capture_next_entry: bool,
    pub closed: bool,
    /// Further exact returns, for example the other half of a melded permanent.
    pub blink_companions: legality_work::Rows<(ObjectRef, Option<(ObjectRef, Player)>)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SearchResult {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.revealed.len() * std::mem::size_of::<ObjectRef>()
            + self.blink_companions.len()
                * std::mem::size_of::<(ObjectRef, Option<(ObjectRef, Player)>)>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SearchChoice {
    pub spec: SearchSpec,
    pub defer_shuffle: bool,
    pub entry_counters: &'static [(CounterKind, u64)],
    pub minimum: u64,
    pub different_names: bool,
    pub include_graveyard: bool,
    /// A mixed search with mandatory finds in its public zone.
    pub require_graveyard_matches: bool,
    pub library_prohibited: bool,
    pub distinct_colors: u8,
    pub distinct_powers: bool,
    pub paired_qualities: Option<&'static [crate::SearchFilter; 2]>,
    pub selected: legality_work::Rows<CardId>,
    /// Cards assigned by the active distribution chooser.
    pub distributed: Option<legality_work::Rows<CardId>>,
    /// Exact selected cards across a suspended distribution.
    pub partition_cohort: Option<Box<[ObjectRef]>>,
    pub destination_pending: bool,
}

// The immutable catalogue bounds the number and length of name keys.
// Compare physical names when *both* cards have Oracle rows, preserving
// the display-name fallback for test cards and other missing entries.
#[derive(Default)]
pub(super) struct SelectedNames {
    physical: std::collections::BTreeSet<&'static str>,
    display: std::collections::BTreeSet<&'static str>,
    missing: std::collections::BTreeSet<&'static str>,
}

/// These facts only depend on the searching player and the state at
/// the start of the visit. Avoid reading unrelated zones for filters
/// that do not need them.
#[derive(Default)]
pub(super) struct SearchFacts {
    graveyard: std::cell::OnceCell<SelectedNames>,
    lands: std::cell::OnceCell<[bool; subtypes::LAND_TYPES.len()]>,
    auras: std::cell::OnceCell<std::collections::BTreeSet<&'static str>>,
    rooms: std::cell::OnceCell<std::collections::BTreeSet<&'static str>>,
    other_creatures: std::cell::OnceCell<std::collections::BTreeSet<&'static str>>,
}

impl SelectedNames {
    pub(super) fn insert(&mut self, card: Card, display: &'static str) {
        self.display.extend(linear::name_keys(display));
        if let Some(names) = outside_names::names(card) {
            self.physical
                .extend(names.iter().flat_map(|n| linear::name_keys(n)));
        } else {
            self.missing.extend(linear::name_keys(display));
        }
    }
    pub(super) fn different(&self, card: Card, display: &'static str) -> bool {
        let compare = if let Some(names) = outside_names::names(card) {
            if names
                .iter()
                .flat_map(|n| linear::name_keys(n))
                .any(|key| self.physical.contains(key))
            {
                return false;
            }
            &self.missing
        } else {
            &self.display
        };
        !linear::name_keys(display).any(|key| compare.contains(key))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SearchChoice {
    pub(super) fn searchable_cards<'a>(
        &self,
        game: &'a Game,
        player: Player,
    ) -> impl Iterator<Item = CardId> + 'a {
        let graveyard = self
            .include_graveyard
            .then(|| Self::graveyard_cards(game, player));
        (!self.library_prohibited)
            .then(|| game.library_search_cards(player))
            .into_iter()
            .flatten()
            .chain(graveyard.into_iter().flatten())
    }

    fn graveyard_cards(game: &Game, player: Player) -> impl Iterator<Item = CardId> + '_ {
        game.state
            .objects
            .iter()
            .enumerate()
            .filter_map(move |(id, object)| {
                (object.owner == player && object.zone == Zone::Graveyard && object.is_card())
                    .then_some(id as CardId)
            })
    }

    pub(super) fn can_finish(&self, game: &Game, player: Player, selected: u64) -> bool {
        selected >= self.minimum
            && (!self.require_graveyard_matches || selected >= self.spec.maximum || {
                // A name found in either zone fills the role. No hidden library card
                // is consulted to decide whether the public matches have been found.
                let available = self.remaining_cards(game, player);
                !Self::graveyard_cards(game, player).any(available)
            })
    }

    fn controller_hand_partition(&self) -> bool {
        self.spec.destination == SearchDestination::ControllerChosenHandRestGraveyard
    }

    pub(super) fn private_hand_partition(&self) -> bool {
        self.controller_hand_partition() && !self.spec.reveal
    }

    pub(super) fn partitions_to_hand(&self) -> bool {
        matches!(
            self.spec.destination,
            SearchDestination::ControllerChosenHandRestGraveyard
                | SearchDestination::OpponentChosenHandRestGraveyard
        )
    }

    pub(super) fn partition_searcher(&self, chooser: Player) -> Player {
        if self.controller_hand_partition() {
            chooser
        } else {
            chooser.other()
        }
    }

    pub(super) fn exact_partition_card(
        &self,
        game: &Game,
        player: Player,
        object: ObjectRef,
    ) -> bool {
        (!self.library_prohibited && game.exact_search_shuffle_card(player, object))
            || (self.include_graveyard
                && game
                    .state
                    .objects
                    .get(object.card as usize)
                    .is_some_and(|o| {
                        o.owner == player
                            && o.zone == Zone::Graveyard
                            && o.is_card()
                            && game.object_ref(object.card) == object
                    }))
    }
    pub(super) fn destinations(
        &self,
        game: &Game,
        player: Player,
    ) -> impl Iterator<Item = SearchDestination> {
        let other = match self.spec.destination {
            SearchDestination::HandOrGraveyard => Some(SearchDestination::Graveyard),
            // Only suspended if the land condition held at the reveal.
            SearchDestination::HandOrBattlefieldIfControlledLandNamed(_) => {
                Some(SearchDestination::Battlefield)
            }
            SearchDestination::HandOrBattlefieldIfArtifact => self
                .selected
                .first()
                .filter(|&&card| {
                    game.card_search_filter_matches(
                        crate::cards::SearchFilter::Artifact,
                        player,
                        card,
                    )
                })
                .map(|_| SearchDestination::Battlefield),
            _ => None,
        };
        std::iter::once(SearchDestination::Hand).chain(other)
    }

    fn qualifies_for_open_role(
        &self,
        game: &Game,
        player: Player,
        facts: &SearchFacts,
        candidate: CardId,
    ) -> bool {
        let Some(roles) = self.paired_qualities else {
            return true;
        };
        let Some(&first) = self.selected.first() else {
            return true;
        };
        let matches = |role: usize, id| game.matches_indexed_filter(facts, roles[role], player, id);
        (matches(0, first) && matches(1, candidate)) || (matches(1, first) && matches(0, candidate))
    }

    /// Build the exclusions once for the whole visit. A new candidate
    /// only needs lookups for its identity, power and printed names.
    pub(super) fn remaining_cards<'a>(
        &'a self,
        game: &'a Game,
        player: Player,
    ) -> impl Fn(CardId) -> bool + 'a {
        let facts = SearchFacts::default();
        let ids = linear::card_ids(&self.selected);
        let query = (self.distinct_powers && !self.selected.is_empty())
            .then(|| game.characteristic_query());
        let mut powers = linear::IdSet::default();
        let mut names = SelectedNames::default();
        for &id in &self.selected {
            if let Some(view) = &query {
                powers.insert(view.stats(id).power.cast_unsigned());
            }
            if self.different_names {
                let card = game.state.objects[id as usize].card;
                names.insert(card, card.name());
            }
        }
        move |candidate| {
            !ids.contains(candidate)
                && game.matches_indexed_filter(&facts, self.spec.filter, player, candidate)
                && self.qualifies_for_open_role(game, player, &facts, candidate)
                && query.as_ref().is_none_or(|view| {
                    !powers.contains(view.stats(candidate).power.cast_unsigned())
                })
                && (!self.different_names || {
                    let card = game.state.objects[candidate as usize].card;
                    names.different(card, card.name())
                })
        }
    }
    pub(super) fn colors_allow(&self, game: &Game, candidate: CardId) -> bool {
        if self.distinct_colors == 0 {
            return true;
        }
        // A bit in reachable denotes a set of occupied WUBRG roles. There are
        // only32 such sets; no greedy commitment of a multicolor card is made.
        let mut reachable = 1u32;
        for &card in self.selected.iter().chain(std::iter::once(&candidate)) {
            let available = game.state.objects[card as usize].card.colors() & self.distinct_colors;
            let mut next = 0u32;
            for occupied in 0u8..32 {
                if reachable & (1u32 << occupied) == 0 {
                    continue;
                }
                for color in 0..5 {
                    let role = 1u8 << color;
                    if available & role != 0 && occupied & role == 0 {
                        next |= 1u32 << (occupied | role);
                    }
                }
            }
            reachable = next;
            if reachable == 0 {
                return false;
            }
        }
        true
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolution_target_controller(&self) -> Option<Player> {
        let resolution = self.state.resolving.as_ref()?;
        resolution
            .target_facts()
            .iter()
            .find(|fact| fact.group == resolution.target_group)
            .map(|fact| fact.controller)
    }

    pub(super) fn card_search_filter_matches(
        &self,
        filter: crate::cards::SearchFilter,
        player: Player,
        id: CardId,
    ) -> bool {
        self.matches_indexed_filter(&SearchFacts::default(), filter, player, id)
    }

    pub(super) fn matches_indexed_filter(
        &self,
        facts: &SearchFacts,
        filter: crate::cards::SearchFilter,
        player: Player,
        id: CardId,
    ) -> bool {
        use crate::cards::SearchFilter;
        let words = self
            .state
            .resolving
            .as_ref()
            .map_or_else(TextChanges::default, |resolution| resolution.item.words());
        linear::evaluate(
            filter,
            |filter| match filter {
                SearchFilter::AnyOf(rows) => linear::Term::Any(rows),
                SearchFilter::AllOf(rows) => linear::Term::All(rows),
                _ => linear::Term::Leaf,
            },
            |raw| match words.search_leaf(raw) {
                filter @ SearchFilter::CreaturePowerOrToughnessAtLeast(_) => {
                    self.object_search_filter_matches(filter, id)
                }
                SearchFilter::Snow => ability_world::CharacteristicWorld::snow(self, id),
                SearchFilter::NameOfOtherControlledCreature => {
                    let present = facts.other_creatures.get_or_init(|| {
                        let source = self.state.resolving.as_ref().and_then(|resolution| {
                            resolution.item.source.map(|source| source.object)
                        });
                        let query = self.characteristic_query();
                        let mut names = std::collections::BTreeSet::new();
                        for (index, object) in self.state.objects.iter().enumerate() {
                            let creature = index as CardId;
                            if object.zone == Zone::Battlefield
                                && object.controller == player
                                && source != Some(self.object_ref(creature))
                                && ability_world::CharacteristicWorld::kinds(&query, creature) & 1
                                    != 0
                            {
                                names.extend(linear::name_keys(
                                    ability_world::CharacteristicWorld::name(&query, creature),
                                ));
                            }
                        }
                        names
                    });
                    linear::name_keys(self.object_name(id)).any(|name| present.contains(name))
                }
                SearchFilter::InstantOrSorceryNameInOwnGraveyard => {
                    if self.current_kinds(id) & (4 | 8) == 0 {
                        return false;
                    }
                    let candidate = self.state.objects[id as usize].card;
                    let names = facts.graveyard.get_or_init(|| {
                        let mut names = SelectedNames::default();
                        for (i, o) in self.state.objects.iter().enumerate() {
                            if o.zone == Zone::Graveyard && o.owner == player && o.is_card() {
                                names.insert(o.card, self.object_name(i as CardId));
                            }
                        }
                        names
                    });
                    !names.different(candidate, self.object_name(id))
                }
                SearchFilter::SharesSacrificedCreatureTypeAtManaValue(value) => {
                    self.current_kinds(id) & 1 != 0
                        && self.object_mana_value(id) == value
                        && self
                            .state
                            .resolving
                            .as_ref()
                            .and_then(|resolution| resolution.item.paid_additional_cost.as_ref())
                            .and_then(|paid| paid.sacrificed_creature_types)
                            .is_some_and(|types| {
                                let candidate = self.object_view(id);
                                types.intersects(
                                    candidate.granted_subtypes.creature_type_set(candidate.card),
                                )
                            })
                }
                SearchFilter::ColorCount(count) => count.matches(self.object_view(id).colors),
                SearchFilter::ColorsAtMostManaValue { colors, maximum } => {
                    self.object_mana_value(id) <= maximum
                        && ability_world::CharacteristicWorld::colors(self, id) & colors != 0
                }
                SearchFilter::KindsSharingColors { kinds, colors }
                | SearchFilter::KindsSharingSourceColors { kinds, colors } => {
                    self.current_kinds(id) & kinds != 0 && self.object_view(id).colors & colors != 0
                }
                SearchFilter::LandWithBasicLandType => {
                    self.current_kinds(id) & crate::cards::LAND_KIND != 0
                        && crate::cards::BasicLandType::ALL
                            .iter()
                            .any(|ty| self.has_subtype(id, ty.name()))
                }
                SearchFilter::BasicLandWithoutControlledLandType => {
                    let card = self.state.objects[id as usize].card;
                    if !card.is_basic_land() {
                        return false;
                    }
                    let present = facts.lands.get_or_init(|| {
                        let mut found = [false; subtypes::LAND_TYPES.len()];
                        for (i, object) in self.state.objects.iter().enumerate() {
                            let other = i as CardId;
                            if object.controller == player
                                && self.on_battlefield(other)
                                && self.current_kinds(other) & 2 != 0
                            {
                                let types = self.granted_subtypes(other);
                                for (slot, kind) in found.iter_mut().zip(subtypes::LAND_TYPES) {
                                    *slot |= types.has(object.card, kind);
                                }
                            }
                        }
                        found
                    });
                    !present
                        .iter()
                        .zip(subtypes::LAND_TYPES)
                        .any(|(&seen, kind)| seen && self.has_subtype(id, kind))
                }
                filter @ (SearchFilter::RoomWithoutSharedName
                | SearchFilter::AuraWithoutSharedNameAtMost(_)) => {
                    let subtype = if let SearchFilter::AuraWithoutSharedNameAtMost(maximum) = filter
                    {
                        if self.object_mana_value(id) > maximum {
                            return false;
                        }
                        "Aura"
                    } else {
                        "Room"
                    };
                    let card = self.state.objects[id as usize].card;
                    if !self.has_subtype(id, subtype) {
                        return false;
                    }
                    let names = if subtype == "Room" {
                        &facts.rooms
                    } else {
                        &facts.auras
                    };
                    let present = names.get_or_init(|| {
                        let mut found = std::collections::BTreeSet::new();
                        for (i, object) in self.state.objects.iter().enumerate() {
                            let other = i as CardId;
                            if object.zone == Zone::Battlefield
                                && object.controller == player
                                && self.has_subtype(other, subtype)
                            {
                                found.extend(linear::name_keys(self.object_name(other)));
                            }
                        }
                        found
                    });
                    !linear::name_keys(card.name()).any(|name| present.contains(name))
                }
                SearchFilter::Historic => ability_world::CharacteristicWorld::historic(self, id),
                SearchFilter::AnyOf(_) | SearchFilter::AllOf(_) => unreachable!(),
                SearchFilter::Subtype(subtype) => self.has_subtype(id, subtype),
                SearchFilter::NonSubtype(subtype) => !self.has_subtype(id, subtype),
                filter => filter.matches_with_kinds(self.state.objects[id as usize].card, || {
                    self.current_kinds(id)
                }),
            },
        )
    }

    pub(super) fn choose_search(&mut self, card: CardId) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search
            .as_mut()
            .or_rollback("search");
        choice.selected.push(card);
        // Selections remain private and in their original zones until FinishSearch. Even
        // a maximum-sized selection has an explicit commit boundary for replay.
    }

    pub(super) fn choose_search_distribution(&mut self, chooser: Player, card: CardId) {
        let resolution = self.state.active_resolution_mut();
        let choice = resolution.search.as_mut().or_rollback("search");
        let (player, count) = match choice.spec.destination {
            SearchDestination::BattlefieldThenHand { battlefield } => (chooser, battlefield),
            SearchDestination::ControllerChosenHandRestGraveyard
            | SearchDestination::OpponentChosenHandRestGraveyard => {
                (choice.partition_searcher(chooser), 1)
            }
            SearchDestination::BattlefieldAndOpponentChosenGraveyard { graveyard } => {
                (chooser.other(), graveyard)
            }
            SearchDestination::OpponentChosenShuffleRestHand { shuffle }
            | SearchDestination::OpponentChosenShuffleRestBattlefield { shuffle } => {
                (chooser.other(), shuffle)
            }
            _ => unreachable!("validated split-search action"),
        };
        let chosen = choice.distributed.as_mut().or_rollback("distributed");
        chosen.push(card);
        if chosen.len() == usize::from(count) {
            self.commit_search(player);
        }
    }

    pub(super) fn finish_search(&mut self, player: Player) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search
            .as_mut()
            .or_rollback("search");
        if matches!(
            choice.spec.destination,
            SearchDestination::HandOrGraveyard | SearchDestination::HandOrBattlefieldIfArtifact
        ) && !choice.selected.is_empty()
        {
            choice.destination_pending = true;
            return;
        }
        match choice.spec.destination {
            SearchDestination::HandOrBattlefieldIfControlledLandNamed(land) => {
                if let Some(&card) = choice.selected.first() {
                    assert!(choice.spec.reveal && choice.selected.len() == 1);
                    let found = self.object_ref(card);
                    self.record_zone_reveal(
                        self.state.objects[card as usize].card,
                        player,
                        Zone::Library,
                    );
                    let may_deploy = self.stat_value(
                        StatValue::NamedCount {
                            name: land.name(),
                            filter: crate::cards::CountFilter::controlled(crate::cards::LAND_KIND),
                        },
                        found,
                        player,
                    ) > 0;
                    let choice = self
                        .state
                        .active_resolution_mut()
                        .search
                        .as_mut()
                        .or_rollback("search");
                    // Retain the exact revealed object across the destination choice.
                    // The commit path rechecks this identity and avoids revealing twice.
                    choice.partition_cohort = Some(Box::new([found]));
                    if may_deploy {
                        choice.destination_pending = true;
                        return;
                    }
                    choice.spec.destination = SearchDestination::Hand;
                }
            }
            SearchDestination::ControllerChosenHandRestGraveyard
            | SearchDestination::OpponentChosenHandRestGraveyard => {
                if choice.partition_cohort.is_some() {
                    // No original candidate remains for the chooser to assign.
                    let searcher = choice.partition_searcher(player);
                    self.commit_search(searcher);
                } else {
                    self.start_search_partition(player, 1);
                }
                return;
            }
            SearchDestination::OpponentChosenShuffleRestHand { shuffle }
            | SearchDestination::OpponentChosenShuffleRestBattlefield { shuffle } => {
                self.start_search_partition(player, shuffle);
                return;
            }
            SearchDestination::BattlefieldThenHand { battlefield } => {
                if battlefield == 0 {
                    choice.distributed = Some(Default::default());
                } else if choice.selected.len() > usize::from(battlefield) {
                    choice.distributed = Some(Default::default());
                    return;
                }
            }
            SearchDestination::BattlefieldAndOpponentChosenGraveyard { graveyard } => {
                assert!(
                    choice.spec.reveal,
                    "opponent assigns revealed search results"
                );
                if graveyard == 0 {
                    choice.distributed = Some(Default::default());
                } else if choice.selected.len() > usize::from(graveyard) {
                    // The selected identities become public when the opponent
                    // takes over. No other library cards are disclosed.
                    choice.distributed = Some(Default::default());
                    let revealed: Vec<_> = choice
                        .selected
                        .iter()
                        .map(|&id| self.state.objects[id as usize].card)
                        .collect();
                    for card in revealed {
                        self.record_zone_reveal(card, player, Zone::Library);
                    }
                    self.state.pending = Pending::EffectSearch {
                        player: player.other(),
                    };
                    return;
                }
            }
            _ => {}
        }
        self.commit_search(player);
    }

    fn start_search_partition(&mut self, player: Player, count: u16) {
        let choice = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .search
            .as_ref()
            .or_rollback("search");
        let controller_chooses = choice.controller_hand_partition();
        assert!(choice.spec.reveal || controller_chooses);
        assert!(!choice.defer_shuffle);
        let cohort: Box<[_]> = choice
            .selected
            .iter()
            .map(|&card| self.object_ref(card))
            .collect();
        if choice.spec.reveal {
            for object in &cohort {
                let card = self.state.objects[object.card as usize].card;
                self.record_zone_reveal(
                    card,
                    player,
                    self.state.objects[object.card as usize].zone,
                );
            }
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search
            .as_mut()
            .or_rollback("search");
        let needs_choice = count != 0 && cohort.len() > usize::from(count);
        choice.distributed = Some(if needs_choice || count == 0 {
            Default::default()
        } else {
            choice.selected.clone()
        });
        choice.partition_cohort = Some(cohort);
        if needs_choice {
            self.state.pending = Pending::EffectSearch {
                player: if controller_chooses {
                    player
                } else {
                    player.other()
                },
            };
        } else {
            self.commit_search(player);
        }
    }

    pub(super) fn exact_search_shuffle_card(&self, player: Player, object: ObjectRef) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|card| {
                card.zone == Zone::Library
                    && card.owner == player
                    && card.is_card()
                    && self.object_ref(object.card) == object
            })
    }

    pub(super) fn revealed_search_cards(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .resolving
            .as_ref()
            .and_then(|r| {
                r.search_result
                    .as_ref()
                    .map(|s| (r.item.controller, &s.revealed))
            })
            .into_iter()
            .flat_map(move |(owner, cards)| {
                cards
                    .iter()
                    .copied()
                    .filter(move |&r| self.exact_search_shuffle_card(owner, r))
            })
    }
    pub(super) fn put_remaining_revealed_search_in_hand(&mut self) {
        let moves = self
            .revealed_search_cards()
            .map(|object| {
                let mut movement = self.entry_move(object.card, Zone::Hand, false);
                movement.reveal_hand = true;
                movement.public_origin = true;
                movement
            })
            .collect();
        if let Some(result) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.search_result.as_mut())
        {
            result.revealed = Box::default();
        }
        self.stage_entries(moves, None);
    }
    fn commit_shuffle_search(&mut self, player: Player, choice: &SearchChoice) {
        let assigned = choice
            .distributed
            .as_ref()
            .or_rollback("assigned shuffle results");
        let enters = matches!(
            choice.spec.destination,
            SearchDestination::OpponentChosenShuffleRestBattlefield { .. }
        );
        let cohort = choice
            .partition_cohort
            .as_ref()
            .or_rollback("revealed search cohort");
        let to_library: Vec<_> = cohort
            .iter()
            .copied()
            .filter(|object| {
                choice.exact_partition_card(self, player, *object)
                    && assigned.contains(&object.card)
                    && self.state.objects[object.card as usize].zone == Zone::Graveyard
            })
            .map(|r| r.card)
            .collect();
        if !to_library.is_empty() {
            let events = self.move_objects_raw(&to_library, Zone::Library);
            self.finish_zone_events(&events, &[]);
        }
        let remaining: Vec<_> = cohort
            .iter()
            .copied()
            .filter(|object| {
                choice.exact_partition_card(self, player, *object)
                    && !assigned.contains(&object.card)
            })
            .map(|object| object.card)
            .collect();
        // Found cards going elsewhere retain their identity through the shuffle.
        let held = remaining
            .iter()
            .copied()
            .filter(|&id| self.state.objects[id as usize].zone == Zone::Library)
            .collect::<Vec<_>>();
        if self.library_card_count(player).saturating_sub(held.len()) > 1 {
            self.forget_library_top(player);
        }
        self.shuffle_library_except(player, &held);
        if !remaining.is_empty() {
            let moves = remaining
                .into_iter()
                .map(|id| {
                    let mut movement = self.entry_move(
                        id,
                        if enters {
                            Zone::Battlefield
                        } else {
                            Zone::Hand
                        },
                        enters && choice.spec.tapped,
                    );
                    movement.public_origin = true;
                    movement.reveal_hand = true;
                    movement
                })
                .collect();
            self.stage_entries(moves, None);
        }
        self.run_program();
    }

    pub(super) fn choose_search_destination(
        &mut self,
        player: Player,
        destination: SearchDestination,
    ) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search
            .as_mut()
            .or_rollback("search");
        // The legal-action visitor validates the chosen destination against the private card.
        assert!(choice.destination_pending);
        choice.destination_pending = false;
        choice.spec.destination = destination;
        self.commit_search(player);
    }
    fn opponent_limits_library_search(&self, searcher: Player) -> bool {
        let query = std::cell::OnceCell::new();
        self.state.static_sources.iter().copied().any(|id| {
            let object = &self.state.objects[id as usize];
            object.zone == Zone::Battlefield
                && object.controller != searcher
                && object
                    .card
                    .static_ability_groups()
                    .iter()
                    .enumerate()
                    .any(|(index, group)| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::OpponentLibrarySearchTopFour
                            )
                        }) && query
                            .get_or_init(|| self.characteristic_query())
                            .continuous_group_available(self.object_ref(id), index, group)
                    })
        })
    }

    pub(super) fn begin_library_search_window(&mut self, searcher: Player, owner: Player) {
        let window = self.opponent_limits_library_search(searcher).then(|| {
            #[cfg(feature = "test-support")]
            {
                let (captures, candidates) = SEARCH_WINDOW_WORK.get();
                SEARCH_WINDOW_WORK.set((captures + 1, candidates));
            }
            let mut cards = [None; 4];
            let library = &self.state.players[owner.index()].library;
            let top = library
                .iter()
                .rev()
                .copied()
                .filter(|&id| self.state.objects[id as usize].is_card());
            // Keep the ordinary library traversal order among the four cards.
            for (slot, id) in cards.iter_mut().rev().zip(top) {
                *slot = Some(self.object_ref(id));
            }
            Box::new(LibrarySearchWindow { owner, cards })
        });
        self.state.active_resolution_mut().library_search_window = window;
    }

    pub(super) fn clear_library_search_window(&mut self) {
        self.state.active_resolution_mut().library_search_window = None;
    }

    fn library_search_window(&self, owner: Player) -> Option<&LibrarySearchWindow> {
        self.state
            .resolving
            .as_ref()?
            .library_search_window
            .as_deref()
            .filter(|window| window.owner == owner)
    }

    pub(super) fn library_search_contains(&self, owner: Player, id: CardId) -> bool {
        self.library_search_window(owner).is_none_or(|window| {
            window
                .cards
                .iter()
                .flatten()
                .any(|&object| object.card == id && self.exact_search_shuffle_card(owner, object))
        })
    }

    pub(super) fn library_search_cards(&self, owner: Player) -> impl Iterator<Item = CardId> + '_ {
        let window = self.library_search_window(owner);
        let unrestricted = window
            .is_none()
            .then_some(self.state.players[owner.index()].library.as_slice());
        window
            .into_iter()
            .flat_map(|window| window.cards.iter().flatten())
            .filter_map(move |&object| {
                #[cfg(feature = "test-support")]
                {
                    let (captures, candidates) = SEARCH_WINDOW_WORK.get();
                    SEARCH_WINDOW_WORK.set((captures, candidates + 1));
                }
                self.exact_search_shuffle_card(owner, object)
                    .then_some(object.card)
            })
            .chain(unrestricted.into_iter().flatten().copied())
    }

    pub(super) fn library_search_prohibited(
        &self,
        effect_controller: Player,
        searcher: Player,
        owner: Player,
    ) -> bool {
        if effect_controller != searcher || searcher != owner {
            return false;
        }
        legality_work::relation_reads(self.state.static_sources.len());
        cast_origins::has_fragment(self, searcher.other(), |fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::OpponentOwnLibrarySearchProhibited
            )
        })
    }

    pub(super) fn resolution_library_search_prohibited(
        &self,
        searcher: Player,
        owner: Player,
    ) -> bool {
        self.state.resolving.as_ref().is_some_and(|resolution| {
            self.library_search_prohibited(resolution.item.controller, searcher, owner)
        })
    }

    pub(super) fn start_library_search(
        &mut self,
        player: Player,
        mut choice: SearchChoice,
    ) -> bool {
        if choice.spec.destination == SearchDestination::BattlefieldAndRemember {
            self.state.active_resolution_mut().remembered_objects = None;
        }
        choice.library_prohibited = self.resolution_library_search_prohibited(player, player);
        if choice.library_prohibited && !choice.include_graveyard {
            self.remember_search_receipt(None);
            if choice.spec.destination == SearchDestination::RememberRevealed
                && let Some(frame) = self.state.active_resolution_mut().search_result.as_mut()
            {
                frame.revealed = Box::default();
            }
            if choice.defer_shuffle {
                self.state.active_resolution_mut().deferred_search_shuffle = true;
            } else {
                self.shuffle_library_cards(player);
            }
            return false;
        }
        if !choice.library_prohibited {
            self.begin_library_search_window(player, player);
        }
        if choice.minimum != 0 {
            let count = self.library_search_window(player).map_or_else(
                || self.library_card_count(player),
                |window| window.cards.iter().flatten().count(),
            );
            choice.minimum = choice
                .minimum
                .min(u64::try_from(count).capacity("library length"));
        }
        self.state.active_resolution_mut().search = Some(Box::new(choice));
        self.state.pending = Pending::EffectSearch { player };
        true
    }

    pub(super) fn library_searched(&mut self, player: Player) {
        // Freeze observers before the found cards move, so a creature fetched
        // by this search does not see the search that found it.
        let sources = self.indexed_trigger_sources(&self.state.draw_sources);
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if let TriggerCondition::LibrarySearched { relation } = ability.condition.event()
                    && relation.matches(source.controller, player)
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state.pending_trigger_mut().event_player = Some(player);
                }
            }
        }
    }
    fn place_searched_cards_on_top(&mut self, player: Player, selected: &[CardId], reveal: bool) {
        // The found cards stay in the same zone and retain their incarnations.
        if self.state.players[player.index()].library.len() > 1 {
            self.forget_library_top(player);
        }
        self.shuffle_library_except(player, selected);
        let library = &mut self.state.players[player.index()].library;
        for &id in selected {
            let position = library
                .iter()
                .position(|&card| card == id)
                .or_rollback("commit search");
            library.remove(position);
            library.push(id);
        }
        if let Some(&id) = selected.last() {
            let top = self.object_ref(id);
            if reveal {
                self.remember_library_top(player, top);
            } else {
                self.remember_private_library_top(player, player, top);
            }
        }
    }

    fn remember_search_receipt(&mut self, found: Option<(ObjectRef, u64, bool, u16)>) {
        if let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search_result
            .as_mut()
        {
            frame.origin = found.map(|(object, ..)| object);
            frame.found_mana_value = found.map(|(_, value, ..)| value);
            frame.found_legendary = found.is_some_and(|(_, _, legendary, _)| legendary);
            frame.found_kinds = found.map_or(0, |(_, _, _, kinds)| kinds);
            frame.exiled = None;
            frame.closed = false;
        }
    }

    fn commit_search(&mut self, player: Player) {
        let mut choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .search
            .take()
            .or_rollback("search");
        self.clear_library_search_window();
        // Both targeted players search as one event. Receipt collection does
        // not shuffle, move cards or queue observers between their choices.
        if !choice.library_prohibited
            && !self
                .state
                .active_resolution()
                .optional_searches
                .as_ref()
                .is_some_and(|sequence| sequence.required_top)
        {
            self.library_searched(player);
        }
        if self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .optional_searches
            .as_ref()
            .is_some_and(|sequence| sequence.simultaneous.is_some())
        {
            let found = choice.selected.first().map(|&id| self.object_ref(id));
            let sequence = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .optional_searches
                .as_mut()
                .or_rollback("optional searches");
            let selected = sequence.simultaneous.as_mut().or_rollback("simultaneous");
            selected[player.index()] = found;
            if sequence.next == sequence.participants().len() {
                self.stage_completed_basic_library_searches();
            }
            self.run_program();
            return;
        }
        let found = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .search_result
            .as_ref()
            .and_then(|_| {
                let &id = choice.selected.first()?;
                Some((
                    self.object_ref(id),
                    self.object_mana_value(id),
                    ability_world::CharacteristicWorld::legendary(self, id),
                    self.current_kinds(id),
                ))
            });
        if choice.defer_shuffle {
            self.state.active_resolution_mut().deferred_search_shuffle = true;
        }
        self.remember_search_receipt(found);
        if matches!(
            choice.spec.destination,
            SearchDestination::OpponentChosenShuffleRestHand { .. }
                | SearchDestination::OpponentChosenShuffleRestBattlefield { .. }
        ) {
            self.commit_shuffle_search(player, &choice);
            return;
        }
        if choice.spec.destination == SearchDestination::Top {
            assert!(
                !choice.defer_shuffle,
                "a top search must shuffle before setting the top"
            );
            self.place_searched_cards_on_top(player, &choice.selected, choice.spec.reveal);
            self.run_program();
            return;
        }
        // A private search does not disclose whether the previously known top
        // was chosen or shuffled away. A singleton library is still deducible.
        if (choice.private_hand_partition()
            || choice.spec.destination == SearchDestination::ExileFaceDown
            || choice.spec.destination == SearchDestination::Hand && !choice.spec.reveal)
            && self.state.players[player.index()].library.len() > 1
        {
            self.forget_library_top(player);
        }
        if choice.spec.destination == SearchDestination::ExileFaceDown {
            let events = self.move_objects_raw(&choice.selected, Zone::Exile);
            for event in &events {
                if event.moved && event.destination == Zone::Exile {
                    self.remember_face_down_exile(event.after, 1 << player.index(), None);
                }
            }
            self.group_face_down_exile_arrivals(&events);
            self.capture_search_result_entry(&events);
            self.finish_zone_events(&events, &[]);
            if !choice.defer_shuffle {
                self.shuffle_library_cards(player);
            }
            self.run_program();
            return;
        }
        let already_revealed = choice.partition_cohort.is_some()
            || matches!(
                choice.spec.destination,
                SearchDestination::BattlefieldAndOpponentChosenGraveyard { graveyard }
                    if graveyard != 0 && choice.selected.len() > usize::from(graveyard)
            );
        if (choice.spec.reveal || choice.spec.destination == SearchDestination::RememberRevealed)
            && !already_revealed
        {
            for &id in &choice.selected {
                let card = self.state.objects[id as usize].card;
                self.record_zone_reveal(card, player, Zone::Library);
            }
        }
        if choice.spec.destination == SearchDestination::RememberRevealed {
            let found = choice
                .selected
                .iter()
                .map(|&card| self.object_ref(card))
                .collect();
            self.state
                .active_resolution_mut()
                .search_result
                .get_or_insert_default()
                .revealed = found;
            if !choice.defer_shuffle {
                self.shuffle_library_cards(player);
            }
            self.run_program();
            return;
        }
        if let Some(cohort) = &choice.partition_cohort {
            choice.selected = cohort
                .iter()
                .copied()
                .filter(|&object| choice.exact_partition_card(self, player, object))
                .map(|object| object.card)
                .collect();
        }
        let moves = choice
            .selected
            .iter()
            .map(|&id| {
                let destination = match choice.spec.destination {
                    SearchDestination::Top
                    | SearchDestination::OpponentChosenShuffleRestHand { .. }
                    | SearchDestination::OpponentChosenShuffleRestBattlefield { .. }
                    | SearchDestination::RememberRevealed => {
                        unreachable!("custom search committed before entry moves")
                    }
                    SearchDestination::HandOrGraveyard
                    | SearchDestination::HandOrBattlefieldIfArtifact
                    | SearchDestination::HandOrBattlefieldIfControlledLandNamed(_) => {
                        unreachable!("destination chosen before movement")
                    }
                    SearchDestination::ExileFaceDown => {
                        unreachable!("face-down exile committed before entry moves")
                    }
                    SearchDestination::LinkedExile
                    | SearchDestination::Exile
                    | SearchDestination::ExileAndRemember
                    | SearchDestination::ExileFreeThisTurn => Zone::Exile,
                    SearchDestination::Hand => Zone::Hand,
                    SearchDestination::BeheldCreatureType => {
                        let kind = self
                            .state
                            .resolving
                            .as_ref()
                            .or_rollback("active resolution")
                            .item
                            .cast
                            .and_then(|c| c.beheld_type);
                        if kind.is_some_and(|kind| {
                            self.state.objects[id as usize]
                                .card
                                .has_subtype(kind.name())
                        }) {
                            Zone::Battlefield
                        } else {
                            Zone::Hand
                        }
                    }
                    SearchDestination::Graveyard => Zone::Graveyard,
                    SearchDestination::Battlefield
                    | SearchDestination::BattlefieldAndRemember
                    | SearchDestination::BattlefieldAttachedToSource => Zone::Battlefield,
                    SearchDestination::BattlefieldIfLandElseHand => {
                        if self.current_kinds(id) & 2 != 0 {
                            Zone::Battlefield
                        } else {
                            Zone::Hand
                        }
                    }
                    SearchDestination::BattlefieldIfManaValueAtMostElseHand(maximum) => {
                        if self.state.objects[id as usize].card.fixed_mana_value() <= maximum {
                            Zone::Battlefield
                        } else {
                            Zone::Hand
                        }
                    }
                    SearchDestination::BattlefieldAndOpponentChosenGraveyard { .. } => {
                        if choice
                            .distributed
                            .as_ref()
                            .is_none_or(|assigned| assigned.contains(&id))
                        {
                            Zone::Graveyard
                        } else {
                            Zone::Battlefield
                        }
                    }
                    SearchDestination::ControllerChosenHandRestGraveyard
                    | SearchDestination::OpponentChosenHandRestGraveyard => {
                        if choice
                            .distributed
                            .as_ref()
                            .or_rollback("distributed")
                            .contains(&id)
                        {
                            Zone::Hand
                        } else {
                            Zone::Graveyard
                        }
                    }
                    SearchDestination::BattlefieldThenHand { .. } => {
                        if choice
                            .distributed
                            .as_ref()
                            .is_none_or(|selected| selected.contains(&id))
                        {
                            Zone::Battlefield
                        } else {
                            Zone::Hand
                        }
                    }
                };
                let mut movement = self.entry_move(
                    id,
                    destination,
                    destination == Zone::Battlefield && choice.spec.tapped,
                );
                if choice.spec.destination == SearchDestination::BattlefieldAttachedToSource {
                    movement.specified_attachment =
                        Some(entries::EntryAttachmentTarget::Permanent(
                            self.state
                                .active_resolution()
                                .item
                                .source
                                .or_rollback("attachment search requires a source")
                                .object,
                        ));
                }
                movement.effect_counters = choice.entry_counters;
                movement.reveal_hand = choice.spec.reveal;
                movement.public_origin = choice.spec.reveal;
                if choice.spec.destination == SearchDestination::ExileFreeThisTurn {
                    movement.exile_free_until_end = Some(player);
                }
                movement
            })
            .collect();
        let shuffle = (!choice.defer_shuffle).then_some(player);
        match choice.spec.destination {
            SearchDestination::ExileAndRemember => {
                self.stage_entries_remembering_objects(moves, Zone::Exile, shuffle);
            }
            SearchDestination::BattlefieldAndRemember => {
                self.stage_entries_remembering_permanents(moves, shuffle);
            }
            _ => self.stage_entries(moves, shuffle),
        }
        if choice.spec.destination == SearchDestination::LinkedExile {
            self.remember_linked_exile(&choice.selected);
        }
        self.run_program();
    }

    pub(super) fn capture_search_result_entry(&mut self, events: &[ZoneChange]) {
        let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.search_result.as_mut())
        else {
            return;
        };
        if frame.closed {
            return;
        }
        frame.closed = true;
        let movement = events
            .iter()
            .find(|event| Some(event.before.reference) == frame.origin && event.moved);
        frame.entered = movement
            .filter(|event| event.destination == Zone::Battlefield)
            .map(|event| event.after);
        frame.entered_controller = frame
            .entered
            .map(|object| self.state.objects[object.card as usize].controller);
        frame.exiled = movement
            .filter(|event| event.destination == Zone::Exile)
            .map(|event| event.after);
        frame.put_in_hand = movement.is_some_and(|event| event.destination == Zone::Hand);
        for (origin, entered) in &mut frame.blink_companions {
            *entered = events.iter().find_map(|event| {
                (event.before.reference == *origin
                    && event.moved
                    && event.destination == Zone::Battlefield)
                    .then_some((
                        event.after,
                        self.state.objects[event.after.card as usize].controller,
                    ))
            });
        }
    }

    pub(super) fn exiled_search_result(&self) -> Option<ObjectRef> {
        self.state
            .resolving
            .as_ref()?
            .search_result
            .as_ref()?
            .exiled
            .filter(|object| {
                self.object_ref(object.card) == *object
                    && self.state.objects[object.card as usize].zone == Zone::Exile
            })
    }
}

/// Public saved recipients: independent of the land/source after destruction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OptionalSearchSequence {
    pub players: [Player; 2],
    pub next: usize,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub land_controller_only: bool,
    /// Private selections until both searches finish. Observations retain
    /// only those visible to the requesting player.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous: Option<[Option<ObjectRef>; 2]>,
    pub maximum: u64,
    #[serde(skip)]
    pub tapped: bool,
    #[serde(skip)]
    pub required_top: bool,
}

impl OptionalSearchSequence {
    fn participants(&self) -> &[Player] {
        if self.land_controller_only || self.required_top && self.players[0] == self.players[1] {
            &self.players[..1]
        } else {
            &self.players
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_targeted_top_searches(&mut self, item: &SpellView) {
        let mut players = self.program_players(PlayerSet::Targeted, item);
        if let Some(first) = players.next() {
            self.state.active_resolution_mut().optional_searches =
                Some(Box::new(OptionalSearchSequence {
                    players: [first, players.next().unwrap_or(first)],
                    next: 0,
                    land_controller_only: false,
                    simultaneous: Some([None; 2]),
                    maximum: 1,
                    tapped: false,
                    required_top: true,
                }));
        }
    }

    pub(super) fn destroy_land_and_search(
        &mut self,
        item: &SpellView,
        land_controller_only: bool,
        extra_basic_for_destroyed_land: bool,
    ) {
        let Some(bound) = item
            .targets
            .first()
            .copied()
            .filter(|bound| self.same_target_object(*bound))
        else {
            return;
        };
        let Target::Card(id) = bound.target else {
            return;
        };
        let affected = self.state.objects[id as usize].controller;
        let destroyed = self.destroy_targets_outcome(&[bound]);
        let extra = extra_basic_for_destroyed_land
            && destroyed
                .iter()
                .any(|event| event.moved && event.before.id == id && event.before.kinds & 2 != 0);
        self.state.active_resolution_mut().optional_searches =
            Some(Box::new(OptionalSearchSequence {
                players: [affected, item.controller],
                next: 0,
                land_controller_only,
                simultaneous: None,
                maximum: 1 + u64::from(extra),
                tapped: extra_basic_for_destroyed_land,
                required_top: false,
            }));
    }
    pub(super) fn nonbasic_land_choice(&self, object: ObjectRef) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|land| {
                land.generation == object.generation
                    && land.zone == Zone::Battlefield
                    && self.current_kinds(object.card) & 2 != 0
                    && !land.card.is_basic_land()
            })
    }

    pub(super) fn finish_destroy_nonbasic_lands_for_each_player(&mut self) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .choice
            .take()
            .or_rollback("pending choice");
        let lands: Vec<_> = choice
            .selected
            .into_iter()
            .flatten()
            .filter(|&object| self.nonbasic_land_choice(object))
            .collect();
        if lands.is_empty() {
            return;
        }
        let events = self.destroy_objects_outcome(lands);
        let active = self.state.active;
        let mut affected = [active, active.other()].into_iter().filter(|&player| {
            events
                .iter()
                .any(|event| event.moved && event.before.controller == player)
        });
        if let Some(first) = affected.next() {
            let second = affected.next();
            self.state.active_resolution_mut().optional_searches =
                Some(Box::new(OptionalSearchSequence {
                    players: [first, second.unwrap_or(first)],
                    next: 0,
                    land_controller_only: second.is_none(),
                    simultaneous: None,
                    maximum: 1,
                    tapped: true,
                    required_top: false,
                }));
        }
    }

    fn stage_completed_basic_library_searches(&mut self) {
        let sequence = self
            .state
            .active_resolution()
            .optional_searches
            .as_ref()
            .or_rollback("optional searches");
        if sequence.required_top {
            return;
        }
        let selected = sequence.simultaneous.as_ref().or_rollback("simultaneous");
        let moves = sequence
            .players
            .into_iter()
            .filter_map(|player| {
                let object = selected[player.index()]
                    .filter(|&object| self.exact_search_shuffle_card(player, object))?;
                Some(self.entry_move(object.card, Zone::Battlefield, false))
            })
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn advance_optional_searches(&mut self) -> bool {
        let mut skipped = false;
        loop {
            let resolution = self.state.active_resolution();
            let Some(sequence) = resolution.optional_searches.as_ref() else {
                return false;
            };
            if resolution.search.is_some() {
                return false;
            }
            let Some(&player) = sequence.participants().get(sequence.next) else {
                break;
            };
            if self.library_search_prohibited(resolution.item.controller, player, player) {
                self.state
                    .active_resolution_mut()
                    .optional_searches
                    .as_mut()
                    .or_rollback("optional searches")
                    .next += 1;
                skipped = true;
            } else {
                if sequence.simultaneous.is_some() {
                    self.choose_optional_search(player, true);
                } else {
                    self.state.pending = Pending::OptionalSearch(player);
                }
                return true;
            }
        }
        let sequence = self
            .state
            .active_resolution()
            .optional_searches
            .as_ref()
            .or_rollback("optional searches");
        if skipped && sequence.simultaneous.is_some() && !sequence.required_top {
            self.stage_completed_basic_library_searches();
            if self.advance_entries_with_resume(false) || self.state.replacements.is_some() {
                return true;
            }
        }
        let sequence = self
            .state
            .active_resolution_mut()
            .optional_searches
            .take()
            .or_rollback("optional searches");
        if let Some(selected) = sequence.simultaneous {
            if sequence.required_top {
                for &player in sequence.participants() {
                    if !self.resolution_library_search_prohibited(player, player) {
                        self.library_searched(player);
                    }
                }
                for &player in sequence.participants() {
                    let held = selected[player.index()]
                        .filter(|&object| self.exact_search_shuffle_card(player, object))
                        .map(|object| object.card);
                    self.place_searched_cards_on_top(player, held.as_slice(), false);
                }
            } else {
                for player in sequence.players {
                    self.shuffle_library_cards(player);
                }
            }
        }
        false
    }
    pub(super) fn choose_optional_search(&mut self, player: Player, accept: bool) {
        let resolution = self.state.active_resolution_mut();
        let sequence = resolution
            .optional_searches
            .as_mut()
            .or_rollback("optional searches");
        sequence.next += 1;
        let (tapped, maximum, required_top) =
            (sequence.tapped, sequence.maximum, sequence.required_top);
        if accept {
            let (filter, destination) = if required_top {
                (crate::SearchFilter::Any, SearchDestination::Top)
            } else {
                (
                    crate::SearchFilter::BasicLand,
                    SearchDestination::Battlefield,
                )
            };
            self.start_library_search(
                player,
                SearchChoice {
                    defer_shuffle: false,
                    spec: SearchSpec {
                        filter,
                        maximum,
                        destination,
                        tapped,
                        reveal: false,
                    },
                    entry_counters: &[],
                    minimum: u64::from(required_top),
                    different_names: false,
                    include_graveyard: false,
                    require_graveyard_matches: false,
                    library_prohibited: false,
                    distinct_colors: 0,
                    distinct_powers: false,
                    paired_qualities: None,
                    selected: Default::default(),
                    distributed: None,
                    partition_cohort: None,
                    destination_pending: false,
                },
            );
        } else {
            self.run_program();
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn captured_entry_results_by_controller(
        &self,
        controller: Player,
        own: bool,
    ) -> Vec<ObjectRef> {
        let Some(frame) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.search_result.as_ref())
        else {
            return Vec::new();
        };
        frame
            .entered
            .zip(frame.entered_controller)
            .into_iter()
            .chain(
                frame
                    .blink_companions
                    .iter()
                    .filter_map(|(_, entered)| *entered),
            )
            .filter_map(|(object, entered_under)| {
                ((entered_under == controller) == own
                    && self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object)
                    .then_some(object)
            })
            .collect()
    }
    pub(super) fn captured_entry_result_has_subtype(&self, subtypes: &[&str]) -> bool {
        self.state
            .resolving
            .as_ref()
            .and_then(|resolution| resolution.search_result.as_ref())
            .is_some_and(|frame| {
                frame
                    .entered
                    .into_iter()
                    .chain(
                        frame
                            .blink_companions
                            .iter()
                            .filter_map(|(_, entered)| entered.map(|(object, _)| object)),
                    )
                    .any(|object| {
                        self.on_battlefield(object.card)
                            && self.object_ref(object.card) == object
                            && subtypes
                                .iter()
                                .any(|subtype| self.has_subtype(object.card, subtype))
                    })
            })
    }

    pub(super) fn captured_entry_result(&self) -> Option<ObjectRef> {
        self.state
            .resolving
            .as_ref()?
            .search_result
            .as_ref()?
            .entered
            .filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
    }
}
