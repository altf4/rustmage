//! Owned, private outside-game selection; the outside pool is not a game zone.
use super::*;

// Test-only trace is deliberately external to owned rules state; each replay
// clears it before recording its independently executed provider sequence.
#[cfg(feature = "test-support")]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
thread_local! {
    static TEST_PROVIDER_TRACE: std::cell::RefCell<Option<Vec<(ObjectRef, u16)>>> = const { std::cell::RefCell::new(None) };
    static TEST_SELF_TRACE: std::cell::RefCell<Option<Vec<(u64, u16)>>> = const { std::cell::RefCell::new(None) };
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn start_self_trace() {
    TEST_SELF_TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn take_self_trace() -> Vec<(u64, u16)> {
    TEST_SELF_TRACE.with(|trace| trace.borrow_mut().take().or_rollback("borrow mut"))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn start_provider_trace() {
    TEST_PROVIDER_TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn take_provider_trace() -> Vec<(ObjectRef, u16)> {
    TEST_PROVIDER_TRACE.with(|trace| trace.borrow_mut().take().or_rollback("borrow mut"))
}
pub use rustmage_actions::Selection;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChoiceKind {
    Companion,
    Pair,
    PrivateOne,
    PrivateTop,
    PublicOne,
    NamedPublic(crate::CardName),
    CreaturePublic,
    NoncreaturePublic,
    Learn,
}

impl ChoiceKind {
    fn accepts(self, card: Card) -> bool {
        match self {
            Self::Learn => card.has_subtype("Lesson"),
            Self::NamedPublic(name) => outside_names::matches(card, name),
            Self::CreaturePublic => card.is_creature(),
            Self::NoncreaturePublic => !card.is_creature(),
            _ => true,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Choice {
    id: u64,
    owner: Player,
    first: Option<Selection>,
    pair: Option<[Selection; 2]>,
    kind: ChoiceKind,
    self_origin: Option<u64>,
    self_effects: &'static [crate::cards::SelfOutsideEntryTemplate],
}
/// Frozen pre-event card facts. This has no `ObjectRef` or in-game origin:
/// the physical outside entry acquires an object identity only on admission.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum OutsideEntryDestination {
    Hand,
    #[allow(
        dead_code,
        reason = "Synthetic replacement foundation is not publicly enabled"
    )]
    Exile,
    #[allow(
        dead_code,
        reason = "Synthetic replacement foundation is not publicly enabled"
    )]
    Prevent,
}
/// A completed outside admission has no source zone or source object. An
/// object reference exists only after an entry actually happened.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutsideAdmissionOutcome {
    Prevented {
        owner: Player,
        card: Card,
    },
    Entered {
        owner: Player,
        card: Card,
        object: ObjectRef,
        destination: OutsideAdmissionDestination,
        reveal_hand: bool,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutsideAdmissionDestination {
    Hand,
    Exile,
    Library,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OutsideEntryReplacement {
    pub id: u64,
    pub destination: OutsideEntryDestination,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OutsideHandEvent {
    owner: Player,
    choice_id: u64,
    selected: Selection,
    pair: Option<[Selection; 2]>,
    revealed: Option<[Card; 2]>,
    reveal_hand: bool,
    card: Card,
    pool_version: u64,
    destination: OutsideEntryDestination,
    choices: legality_work::Rows<OutsideEntryReplacement>,
    applied: legality_work::Rows<u64>,
    self_origin: Option<u64>,
    self_effects: &'static [crate::cards::SelfOutsideEntryTemplate],
    self_applied: legality_work::Rows<u16>,
    self_choices: legality_work::Rows<u16>,
    provider_applied: legality_work::Rows<(ObjectRef, u16)>,
    provider_choices: legality_work::Rows<(ObjectRef, u16, OutsideEntryDestination)>,
    shuffle_after: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct OutsideChoiceView {
    pub owner: Player,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<Vec<Card>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<Selection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revealed: Option<[Card; 2]>,
}
/// A public competing replacement offered for the currently selected card.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OutsideEntryProviderView {
    pub source: ObjectRef,
    pub ability: u16,
    pub destination: OutsideEntryDestination,
}
/// A replacement belonging to the resolving instruction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OutsideEntrySelfEffectView {
    pub effect: u16,
    pub destination: OutsideEntryDestination,
}
/// Public admission and replacement facts; private outside-pool indices are omitted.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OutsideEntryReplacementView {
    pub player: Player,
    pub card: Card,
    pub destination: OutsideEntryDestination,
    pub providers: Vec<OutsideEntryProviderView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub self_effects: Vec<OutsideEntrySelfEffectView>,
}
// Count names rather than testing every pair. Large casual collections may
// contain many duplicates, and action enumeration must not become quadratic.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct NameIndex {
    total: usize,
    // Both maps are keyed by single or paired printed names, with
    // bounded depth independent of sideboard size.
    single: std::collections::BTreeMap<&'static str, usize>,
    pairs: std::collections::BTreeMap<(&'static str, &'static str), usize>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl NameIndex {
    fn keys(card: Card) -> Vec<&'static str> {
        let mut names: Vec<_> = outside_names::names(card)
            .or_rollback("validated outside card")
            .iter()
            .map(|name| crate::card_names::comparison_key(name))
            .collect();
        if names.len() == 2 && names[0] > names[1] {
            names.swap(0, 1);
        }
        names.dedup();
        names
    }
    fn new(state: &OutsideGameState, owner: Player, candidates: &[Selection]) -> Self {
        let mut result = Self {
            total: candidates.len(),
            single: Default::default(),
            pairs: Default::default(),
        };
        for &candidate in candidates {
            let names = Self::keys(state.card(owner, candidate));
            for &name in &names {
                *result.single.entry(name).or_default() += 1;
            }
            if names.len() == 2 {
                *result.pairs.entry((names[0], names[1])).or_default() += 1;
            }
        }
        result
    }
    fn has_distinct(&self, card: Card) -> bool {
        let names = Self::keys(card);
        let mut overlapping = names
            .iter()
            .map(|n| self.single.get(n).copied().unwrap_or(0))
            .sum::<usize>();
        if names.len() == 2 {
            overlapping -= self.pairs.get(&(names[0], names[1])).copied().unwrap_or(0);
        }
        overlapping < self.total
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl OutsideGameState {
    pub(super) fn card(&self, owner: Player, selection: Selection) -> Card {
        match selection {
            Selection::Pool(index) => self.pools[owner.index()][usize::from(index)],
            Selection::Basic(card) => card,
        }
    }
    pub(super) fn checked_card(&self, owner: Player, selection: Selection) -> Option<Card> {
        match selection {
            Selection::Pool(index) => self.pools[owner.index()].get(usize::from(index)).copied(),
            Selection::Basic(card) if self.mode == OutsideGameMode::LimitedSideboard => Some(card),
            Selection::Basic(_) => None,
        }
    }
    pub(super) fn candidates(&self, owner: Player) -> Vec<Selection> {
        let mut result: Vec<_> = (0..self.pools[owner.index()].len())
            .map(|i| Selection::Pool(u16::try_from(i).capacity("pool bound")))
            .collect();
        if self.mode == OutsideGameMode::LimitedSideboard {
            result.extend(
                [
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                ]
                .into_iter()
                .map(Selection::Basic),
            );
        }
        result
    }
    pub(super) fn take_card(&mut self, owner: Player, selection: Selection, obscure: bool) -> Card {
        match selection {
            Selection::Pool(index) => {
                let player = owner.index();
                let revealed_companion = self.companions.remove_slot(owner, index);
                let next_version = self.pool_versions[player]
                    .checked_add(1)
                    .capacity("outside pool version exhausted");
                let known = &mut self.known[player];
                if obscure {
                    known.clear();
                    known.extend(revealed_companion);
                } else {
                    known.retain(|&entry| entry != index);
                    for entry in known {
                        if *entry > index {
                            *entry -= 1;
                        }
                    }
                }
                self.pool_versions[player] = next_version;
                self.pools[player].remove(usize::from(index))
            }
            Selection::Basic(card) => card,
        }
    }
    fn distinct(&self, owner: Player, a: Selection, b: Selection) -> bool {
        a != b && outside_names::different(self.card(owner, a), self.card(owner, b)) == Some(true)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_outside_choice(&mut self, owner: Player) -> bool {
        self.start_outside_choice_inner(owner, ChoiceKind::Pair, None, &[])
    }
    pub(super) fn start_outside_choice_with_self(
        &mut self,
        owner: Player,
        origin: u64,
        effects: &'static [crate::cards::SelfOutsideEntryTemplate],
    ) -> bool {
        u16::try_from(effects.len()).capacity("outside self replacement count exhausted");
        self.start_outside_choice_inner(owner, ChoiceKind::Pair, Some(origin), effects)
    }
    pub(super) fn start_single_outside_choice(&mut self, owner: Player, origin: u64) {
        self.start_outside_choice_inner(owner, ChoiceKind::PrivateOne, Some(origin), &[]);
    }
    pub(super) fn start_creature_outside_choice(&mut self, owner: Player, origin: u64) {
        self.start_outside_choice_inner(owner, ChoiceKind::CreaturePublic, Some(origin), &[]);
    }
    pub(super) fn start_noncreature_outside_choice(&mut self, owner: Player, origin: u64) {
        self.start_outside_choice_inner(owner, ChoiceKind::NoncreaturePublic, Some(origin), &[]);
    }
    pub(super) fn start_named_outside_choice(
        &mut self,
        owner: Player,
        origin: u64,
        name: crate::CardName,
    ) {
        self.start_outside_choice_inner(owner, ChoiceKind::NamedPublic(name), Some(origin), &[]);
    }
    pub(super) fn start_outside_top_choice(&mut self, owner: Player) {
        self.start_outside_choice_inner(owner, ChoiceKind::PrivateTop, None, &[]);
    }
    pub(super) fn start_learn(&mut self, owner: Player, origin: u64) {
        self.start_outside_choice_inner(owner, ChoiceKind::Learn, Some(origin), &[]);
    }
    pub(super) fn learning(&self) -> bool {
        matches!(self.state.pending, Pending::OutsideGameChoice { .. })
            && self
                .state
                .outside_game
                .as_ref()
                .and_then(|s| s.choice.as_ref())
                .is_some_and(|choice| choice.kind == ChoiceKind::Learn)
    }
    fn visit_in_game_learn_choices(
        &self,
        owner: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        for (index, object) in self.state.objects.iter().enumerate() {
            if object.owner != owner || !object.is_card() {
                continue;
            }
            let id = index as CardId;
            if object.zone == Zone::Hand && emit(Action::Discard { card: id }) {
                return true;
            }
            if object.zone != Zone::Graveyard {
                continue;
            }
            let reference = self.object_ref(id);
            let has_replacement = object.card.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ReturnFromGraveyardInsteadOfLearn
                    )
                })
            });
            // Layer evaluation has no battlefield group row for a card in a graveyard.
            if has_replacement
                && self.printed_abilities_available(id)
                && !ability_world::CharacteristicWorld::direct_entry_prohibited(self, id)
                && emit(Action::SelectGraveyardReturn { object: reference })
            {
                return true;
            }
        }
        false
    }
    fn start_outside_choice_inner(
        &mut self,
        owner: Player,
        kind: ChoiceKind,
        self_origin: Option<u64>,
        self_effects: &'static [crate::cards::SelfOutsideEntryTemplate],
    ) -> bool {
        // Always offer a private decline, even with no valid pair: skipping
        // this decision would disclose information about the hidden pool.
        let state = self.state.outside_game.get_or_insert_with(|| {
            Box::new(OutsideGameState {
                companions: Default::default(),
                mode: OutsideGameMode::CasualCollection,
                pools: Default::default(),
                choice: None,
                pending_entry: None,
                pool_versions: [0; 2],
                plays_remaining: [0; 2],
                next_choice_id: 0,
                known: Default::default(),
            })
        });
        let next_choice_id = state
            .next_choice_id
            .checked_add(1)
            .capacity("outside choice identity exhausted");
        let id = state.next_choice_id;
        state.next_choice_id = next_choice_id;
        // Replacing the choice invalidates its old uncommitted plan.
        state.pending_entry = None;
        state.choice = Some(Choice {
            id,
            owner,
            first: None,
            pair: None,
            kind,
            self_origin,
            self_effects,
        });
        self.state.pending = Pending::OutsideGameChoice { player: owner };
        true
    }
    pub(super) fn visit_outside_choices(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let Some(state) = self.state.outside_game.as_ref() else {
            return false;
        };
        let Some(choice) = state.choice.as_ref() else {
            return false;
        };
        if choice.pair.is_some() {
            return emit(Action::ChooseOutsideRevealed { index: 0 })
                || emit(Action::ChooseOutsideRevealed { index: 1 });
        }
        if emit(Action::DeclineOutsideCards) {
            return true;
        }
        if choice.kind == ChoiceKind::Learn && self.visit_in_game_learn_choices(choice.owner, emit)
        {
            return true;
        }
        // CR 723.4 hides outside cards from a player's controller. Wizards'
        // Mindslaver release note says that controller cannot have the player
        // choose cards outside the game; do not expose candidate IDs or names.
        if self.decision_controller(choice.owner) != choice.owner {
            return false;
        }
        if choice.first.is_some() && emit(Action::CancelOutsideCard) {
            return true;
        }
        let candidates = state.candidates(choice.owner);
        let names = (choice.kind == ChoiceKind::Pair && choice.first.is_none())
            .then(|| NameIndex::new(state, choice.owner, &candidates));
        for &candidate in &candidates {
            if !choice.kind.accepts(state.card(choice.owner, candidate)) {
                continue;
            }
            let legal = choice.kind != ChoiceKind::Pair
                || if let Some(first) = choice.first {
                    state.distinct(choice.owner, first, candidate)
                } else {
                    match names.as_ref() {
                        Some(value) => value,
                        None => return false,
                    }
                    .has_distinct(state.card(choice.owner, candidate))
                };
            let action = match candidate {
                Selection::Pool(index) => Action::ChooseOutsideCard { index },
                Selection::Basic(card) => Action::ChooseOutsideBasic { card },
            };
            if legal && emit(action) {
                return true;
            }
        }
        false
    }
    pub(super) fn outside_choice_view(&self, viewer: Player) -> Option<OutsideChoiceView> {
        let state = self.state.outside_game.as_ref()?;
        let choice = state.choice.as_ref()?;
        let private = viewer == choice.owner;
        Some(OutsideChoiceView {
            owner: choice.owner,
            pool: private.then(|| state.pools[choice.owner.index()].to_vec()),
            first: if private { choice.first } else { None },
            revealed: choice.pair.map(|p| {
                [
                    state.card(choice.owner, p[0]),
                    state.card(choice.owner, p[1]),
                ]
            }),
        })
    }
    pub(super) fn owned_outside_view(&self, viewer: Player) -> Option<[Option<Vec<Card>>; 2]> {
        let state = self.state.outside_game.as_ref()?;
        let visible = std::array::from_fn(|i| {
            let owner = if i == 0 { Player::P0 } else { Player::P1 };
            (viewer == owner && !state.pools[i].is_empty()).then(|| state.pools[i].to_vec())
        });
        visible.iter().any(Option::is_some).then_some(visible)
    }
    pub(super) fn sideboard_counts_view(&self) -> Option<[usize; 2]> {
        let state = self.state.outside_game.as_ref()?;
        (state.mode != OutsideGameMode::CasualCollection)
            .then(|| std::array::from_fn(|p| state.pools[p].len()))
    }
    pub(super) fn known_outside_view(&self) -> Option<[Vec<Card>; 2]> {
        let state = self.state.outside_game.as_ref()?;
        state.known.iter().any(|v| !v.is_empty()).then(|| {
            std::array::from_fn(|p| {
                state.known[p]
                    .iter()
                    .map(|i| state.pools[p][usize::from(*i)])
                    .collect()
            })
        })
    }
    pub(super) fn choose_outside_card(&mut self, selected: Selection) {
        if let Pending::OutsideGameChoice { player } = self.state.pending
            && let Selection::Pool(slot) = selected
            && self
                .state
                .outside_game
                .as_ref()
                .and_then(|state| state.choice.as_ref())
                .is_some_and(|choice| {
                    matches!(
                        choice.kind,
                        ChoiceKind::Learn
                            | ChoiceKind::CreaturePublic
                            | ChoiceKind::NoncreaturePublic
                    )
                })
        {
            self.reveal_outside_pool_card(player, slot);
        }
        let state = self.state.outside_game.as_mut().or_rollback("outside game");
        let choice = state.choice.as_mut().or_rollback("pending choice");
        if choice.kind == ChoiceKind::PrivateTop {
            let owner = choice.owner;
            state.choice = None;
            let card = state.take_card(owner, selected, true);
            self.forget_library_top(owner);
            let top =
                self.admit_outside_card(owner, card, OutsideAdmissionDestination::Library, false);
            self.remember_private_library_top(owner, owner, top);
            self.run_program();
            return;
        }
        if choice.kind != ChoiceKind::Pair {
            choice.first = Some(selected);
            assert!(
                self.plan_outside_selection(selected),
                "validated single outside selection"
            );
            self.advance_outside_entry();
            return;
        }
        if let Some(first) = choice.first {
            choice.pair = Some([first, selected]);
            for entry in [first, selected] {
                if let Selection::Pool(index) = entry {
                    let known = &mut state.known[choice.owner.index()];
                    if !known.contains(&index) {
                        known.push(index);
                    }
                }
            }
            self.state.pending = Pending::OutsideGameChoice {
                player: choice.owner.other(),
            };
        } else {
            choice.first = Some(selected);
        }
    }
    pub(super) fn cancel_outside_card(&mut self) {
        self.state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .choice
            .as_mut()
            .or_rollback("pending choice")
            .first = None;
    }
    pub(super) fn decline_outside_cards(&mut self) {
        let state = self.state.outside_game.as_mut().or_rollback("outside game");
        state.choice = None;
        state.pending_entry = None;
        self.run_program();
    }
    /// Freeze the physical slot and pool version without consuming the card.
    /// The choice stays owned until commitment; this is not a zone-change event.
    pub(super) fn plan_outside_hand(&mut self, index: u8) -> bool {
        let Some(selected) = self
            .state
            .outside_game
            .as_ref()
            .and_then(|s| s.choice.as_ref())
            .and_then(|choice| choice.pair)
            .and_then(|pair| pair.get(usize::from(index)).copied())
        else {
            return false;
        };
        self.plan_outside_selection(selected)
    }
    fn plan_outside_selection(&mut self, selected: Selection) -> bool {
        let Some(state) = self.state.outside_game.as_mut() else {
            return false;
        };
        let Some(choice) = state.choice.as_ref() else {
            return false;
        };
        if state.pending_entry.is_some() {
            return false;
        }
        let Some(card) = state.checked_card(choice.owner, selected) else {
            return false;
        };
        if !choice.kind.accepts(card) {
            return false;
        }
        let revealed = if let Some(pair) = choice.pair {
            let [Some(first), Some(second)] =
                pair.map(|entry| state.checked_card(choice.owner, entry))
            else {
                return false;
            };
            Some([first, second])
        } else {
            None
        };
        state.pending_entry = Some(OutsideHandEvent {
            owner: choice.owner,
            choice_id: choice.id,
            selected,
            pair: choice.pair,
            revealed,
            reveal_hand: choice.kind != ChoiceKind::PrivateOne,
            card,
            pool_version: state.pool_versions[choice.owner.index()],
            destination: OutsideEntryDestination::Hand,
            choices: Default::default(),
            applied: Default::default(),
            self_origin: choice.self_origin,
            self_effects: choice.self_effects,
            self_applied: Default::default(),
            self_choices: Default::default(),
            provider_applied: Default::default(),
            provider_choices: Default::default(),
            shuffle_after: false,
        });
        true
    }

    /// Memory owned by an uncommitted replacement continuation.
    pub(super) fn outside_entry_bytes(&self) -> usize {
        self.state
            .outside_game
            .as_ref()
            .and_then(|s| s.pending_entry.as_ref())
            .map_or(0, |event| {
                event.choices.len() * std::mem::size_of::<OutsideEntryReplacement>()
                    + event.applied.len() * std::mem::size_of::<u64>()
                    + (event.self_applied.len() + event.self_choices.len())
                        * std::mem::size_of::<u16>()
                    + event.provider_applied.len() * std::mem::size_of::<(ObjectRef, u16)>()
                    + event.provider_choices.len()
                        * std::mem::size_of::<(ObjectRef, u16, OutsideEntryDestination)>()
            })
    }

    /// Discover live replacement providers for the owned outside admission.
    /// Provider identities refer to battlefield objects, never to the card
    /// outside the game. The caller must retain applied identities with the
    /// event and re-discover after every transformation.
    fn outside_entry_providers(
        &self,
        event: &OutsideHandEvent,
        used: &[(ObjectRef, u16)],
    ) -> Vec<(ObjectRef, u16, OutsideEntryDestination)> {
        use crate::cards::{
            CastRelation, OutsideEntryEffectDestination as Destination, ReplacementSpec,
            StaticAbilityFragment,
        };
        let current = match event.destination {
            OutsideEntryDestination::Hand => Destination::Hand,
            OutsideEntryDestination::Exile => Destination::Exile,
            OutsideEntryDestination::Prevent => return Vec::new(),
        };
        let world = self.characteristic_query();
        let mut providers = Vec::new();
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            let source = self.object_ref(id);
            for (index, spec) in object.card.replacement_effects().iter().enumerate() {
                let ability = u16::try_from(index).capacity("replacement index");
                let ReplacementSpec::OutsideEntry { relation, from, to } = *spec else {
                    continue;
                };
                let related = match relation {
                    CastRelation::You => event.owner == object.controller,
                    CastRelation::Opponent => event.owner != object.controller,
                    CastRelation::Any => true,
                };
                if !related || from != current || used.contains(&(source, ability)) {
                    continue;
                }
                if !ability_world::CharacteristicWorld::fragment_available(
                    &world,
                    id,
                    |fragment| matches!(fragment, StaticAbilityFragment::Replacement(slot, _) if *slot == ability),
                ) {
                    continue;
                }
                let destination = match to {
                    Destination::Hand => OutsideEntryDestination::Hand,
                    Destination::Exile => OutsideEntryDestination::Exile,
                    Destination::Prevent => OutsideEntryDestination::Prevent,
                };
                providers.push((source, ability, destination));
            }
        }
        providers
    }

    /// Prepare the next live provider decision. No card is consumed here; a
    /// suspended continuation owns both candidate and already-applied keys.
    /// Resolving-effect self replacements are prepared before battlefield
    /// providers. Commit-time observers see only the actual destination.
    pub(super) fn prepare_outside_entry_providers(&mut self) -> bool {
        let Some(event) = self
            .state
            .outside_game
            .as_ref()
            .and_then(|s| s.pending_entry.as_ref())
        else {
            return false;
        };
        if !event.provider_choices.is_empty()
            || !event.self_choices.is_empty()
            || !event.choices.is_empty()
        {
            return false;
        }
        let current = match event.destination {
            OutsideEntryDestination::Hand => crate::cards::OutsideEntryEffectDestination::Hand,
            OutsideEntryDestination::Exile => crate::cards::OutsideEntryEffectDestination::Exile,
            OutsideEntryDestination::Prevent => {
                crate::cards::OutsideEntryEffectDestination::Prevent
            }
        };
        let self_choices: Vec<u16> =
            if current == crate::cards::OutsideEntryEffectDestination::Prevent {
                Vec::new()
            } else {
                event
                    .self_effects
                    .iter()
                    .enumerate()
                    .filter_map(|(i, effect)| {
                        let id = u16::try_from(i).capacity("validated self effect index");
                        (effect.from == current && !event.self_applied.contains(&id)).then_some(id)
                    })
                    .collect()
            };
        // CR 616.1a: resolving-effect self replacements precede other providers.
        let providers = if self_choices.is_empty() {
            self.outside_entry_providers(event, &event.provider_applied)
        } else {
            Vec::new()
        };
        let event = self
            .state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .pending_entry
            .as_mut()
            .or_rollback("pending entry");
        event.self_choices = self_choices.into();
        event.provider_choices = providers.into();
        true
    }

    fn outside_event_is_current(&self) -> bool {
        let Some(state) = self.state.outside_game.as_ref() else {
            return false;
        };
        let Some(event) = state.pending_entry.as_ref() else {
            return false;
        };
        let Some(choice) = state.choice.as_ref() else {
            return false;
        };
        choice.owner == event.owner
            && event.self_origin.is_none_or(|origin| {
                self.state
                    .resolving
                    .as_ref()
                    .is_some_and(|resolving| resolving.item.id == origin)
            })
            && choice.id == event.choice_id
            && choice.pair == event.pair
            && (choice.kind != ChoiceKind::PrivateOne) == event.reveal_hand
            && choice.self_origin == event.self_origin
            && choice.self_effects == event.self_effects
            && state.pool_versions[event.owner.index()] == event.pool_version
            && state.checked_card(event.owner, event.selected) == Some(event.card)
            && choice.kind.accepts(event.card)
            && match (event.pair, event.revealed) {
                (Some(pair), Some(revealed)) => {
                    pair.map(|entry| state.checked_card(event.owner, entry)) == revealed.map(Some)
                }
                (None, None) => {
                    choice.kind != ChoiceKind::Pair && choice.first == Some(event.selected)
                }
                _ => false,
            }
    }
    fn apply_outside_self(&mut self, id: u16) -> bool {
        if !self.outside_event_is_current() {
            return false;
        }
        let event = self
            .state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .pending_entry
            .as_mut()
            .or_rollback("pending entry");
        if !event.self_choices.contains(&id)
            || event.self_applied.contains(&id)
            || event.self_origin.is_none()
        {
            return false;
        }
        let effect = event.self_effects[usize::from(id)];
        event.destination = match effect.to {
            crate::cards::OutsideEntryEffectDestination::Hand => OutsideEntryDestination::Hand,
            crate::cards::OutsideEntryEffectDestination::Exile => OutsideEntryDestination::Exile,
            crate::cards::OutsideEntryEffectDestination::Prevent => {
                OutsideEntryDestination::Prevent
            }
        };
        event.self_applied.push(id);
        #[cfg(feature = "test-support")]
        TEST_SELF_TRACE.with(|trace| {
            if let Some(events) = trace.borrow_mut().as_mut() {
                events.push((event.self_origin.or_rollback("self origin"), id));
            }
        });
        event.self_choices.clear();
        true
    }

    /// Apply a selected frozen provider only if it is still live and the
    /// entire outside selection still matches the pending event.
    pub(super) fn apply_outside_entry_provider(&mut self, source: ObjectRef, ability: u16) -> bool {
        if !self.outside_event_is_current() {
            return false;
        }
        let event = self
            .state
            .outside_game
            .as_ref()
            .or_rollback("outside game")
            .pending_entry
            .as_ref()
            .or_rollback("pending entry");
        let Some(candidate) = event
            .provider_choices
            .iter()
            .find(|(s, a, _)| *s == source && *a == ability)
            .copied()
        else {
            return false;
        };
        if !self
            .outside_entry_providers(event, &event.provider_applied)
            .contains(&candidate)
        {
            return false;
        }
        let event = self
            .state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .pending_entry
            .as_mut()
            .or_rollback("pending entry");
        event.destination = candidate.2;
        event.provider_applied.push((source, ability));
        #[cfg(feature = "test-support")]
        TEST_PROVIDER_TRACE.with(|trace| {
            if let Some(events) = trace.borrow_mut().as_mut() {
                events.push((source, ability));
            }
        });
        event.provider_choices.clear();
        true
    }

    /// Synthetic providers exercise the owned plan without exposing an
    /// incomplete replacement decision in the production public API.
    #[cfg(feature = "test-support")]
    pub(super) fn offer_outside_entry_replacements(
        &mut self,
        choices: Vec<OutsideEntryReplacement>,
    ) -> bool {
        let Some(event) = self
            .state
            .outside_game
            .as_mut()
            .and_then(|state| state.pending_entry.as_mut())
        else {
            return false;
        };
        if !event.choices.is_empty()
            || event.destination == OutsideEntryDestination::Prevent
            || choices.is_empty()
            || choices
                .iter()
                .any(|effect| event.applied.contains(&effect.id))
            || choices
                .iter()
                .enumerate()
                .any(|(i, effect)| choices[..i].iter().any(|prior| prior.id == effect.id))
        {
            return false;
        }
        event.choices = choices.into();
        true
    }
    #[cfg(feature = "test-support")]
    pub(super) fn choose_outside_entry_replacement(&mut self, id: u64) -> bool {
        let Some(event) = self
            .state
            .outside_game
            .as_mut()
            .and_then(|state| state.pending_entry.as_mut())
        else {
            return false;
        };
        let Some(effect) = event.choices.iter().find(|effect| effect.id == id).copied() else {
            return false;
        };
        event.destination = effect.destination;
        event.applied.push(effect.id);
        event.choices.clear();
        true
    }

    pub(super) fn admit_combined_search_card(
        &mut self,
        owner: Player,
        index: u16,
        shuffle_after: bool,
    ) {
        let selected = Selection::Pool(index);
        let origin = self.state.active_resolution().item.id;
        self.start_outside_choice_inner(owner, ChoiceKind::PublicOne, Some(origin), &[]);
        self.state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .choice
            .as_mut()
            .or_rollback("pending choice")
            .first = Some(selected);
        assert!(self.plan_outside_selection(selected));
        self.reveal_outside_pool_card(owner, index);
        self.state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .pending_entry
            .as_mut()
            .or_rollback("pending entry")
            .shuffle_after = shuffle_after;
        self.advance_outside_entry();
    }

    pub(super) fn choose_outside_revealed(&mut self, index: u8) {
        assert!(self.plan_outside_hand(index), "validated outside selection");
        self.advance_outside_entry();
    }
    fn advance_outside_entry(&mut self) {
        loop {
            assert!(
                self.prepare_outside_entry_providers(),
                "valid outside continuation"
            );
            let event = self
                .state
                .outside_game
                .as_ref()
                .or_rollback("outside game")
                .pending_entry
                .as_ref()
                .or_rollback("pending entry");
            match event.self_choices.as_slice() {
                [effect] => {
                    let effect = *effect;
                    assert!(self.apply_outside_self(effect));
                    continue;
                }
                [_, _, ..] => {
                    let player = event.owner;
                    self.state.pending = Pending::OutsideEntryReplacement { player };
                    return;
                }
                [] => {}
            }
            match event.provider_choices.as_slice() {
                [] => {
                    let shuffle = event.shuffle_after.then_some(event.owner);
                    let companion = self
                        .state
                        .outside_game
                        .as_ref()
                        .or_rollback("outside game")
                        .choice
                        .as_ref()
                        .or_rollback("pending choice")
                        .kind
                        == ChoiceKind::Companion;
                    let owner = event.owner;
                    assert!(
                        self.commit_outside_hand(),
                        "outside selection remains valid"
                    );
                    if let Some(player) = shuffle {
                        self.shuffle_library_cards(player);
                    }
                    if companion {
                        self.state.pending = Pending::Priority;
                        self.state.priority = owner;
                        self.state.passes = 0;
                        return;
                    }
                    self.run_program();
                    return;
                }
                [(source, ability, _)] => {
                    let (source, ability) = (*source, *ability);
                    assert!(self.apply_outside_entry_provider(source, ability));
                }
                _ => {
                    let player = event.owner;
                    self.state.pending = Pending::OutsideEntryReplacement { player };
                    return;
                }
            }
        }
    }
    pub(super) fn visit_outside_entry_replacements(
        &self,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(event) = self
            .state
            .outside_game
            .as_ref()
            .and_then(|s| s.pending_entry.as_ref())
        else {
            return false;
        };
        if event
            .self_choices
            .iter()
            .any(|effect| emit(Action::ChooseOutsideSelfReplacement { effect: *effect }))
        {
            return true;
        }
        event.provider_choices.iter().any(|(source, ability, _)| {
            emit(Action::ChooseOutsideEntryReplacement {
                source: *source,
                ability: *ability,
            })
        })
    }
    pub(super) fn outside_entry_replacement_view(
        &self,
        viewer: Player,
    ) -> Option<OutsideEntryReplacementView> {
        let Pending::OutsideEntryReplacement { player } = self.state.pending else {
            return None;
        };
        let event = self.state.outside_game.as_ref()?.pending_entry.as_ref()?;
        if !event.reveal_hand && viewer != event.owner {
            return None;
        }
        Some(OutsideEntryReplacementView {
            player,
            card: event.card,
            destination: event.destination,
            self_effects: event
                .self_choices
                .iter()
                .map(|effect| {
                    let destination = match event.self_effects[usize::from(*effect)].to {
                        crate::cards::OutsideEntryEffectDestination::Hand => {
                            OutsideEntryDestination::Hand
                        }
                        crate::cards::OutsideEntryEffectDestination::Exile => {
                            OutsideEntryDestination::Exile
                        }
                        crate::cards::OutsideEntryEffectDestination::Prevent => {
                            OutsideEntryDestination::Prevent
                        }
                    };
                    OutsideEntrySelfEffectView {
                        effect: *effect,
                        destination,
                    }
                })
                .collect(),
            providers: event
                .provider_choices
                .iter()
                .map(|(source, ability, destination)| OutsideEntryProviderView {
                    source: *source,
                    ability: *ability,
                    destination: *destination,
                })
                .collect(),
        })
    }
    pub(super) fn choose_outside_self(&mut self, effect: u16) {
        assert!(
            self.apply_outside_self(effect),
            "validated outside self replacement"
        );
        self.advance_outside_entry();
    }
    pub(super) fn choose_outside_provider(&mut self, source: ObjectRef, ability: u16) {
        assert!(
            self.apply_outside_entry_provider(source, ability),
            "validated outside replacement"
        );
        self.advance_outside_entry();
    }
    /// A successful admission has a destination and a new object, with no prior game zone.
    fn record_outside_admission(&mut self, outcome: OutsideAdmissionOutcome) {
        match outcome {
            OutsideAdmissionOutcome::Prevented { owner, card } => {
                let _ = (owner, card);
            }
            OutsideAdmissionOutcome::Entered {
                owner,
                card,
                object,
                destination,
                reveal_hand,
            } => {
                let admitted = &self.state.objects[object.card as usize];
                debug_assert_eq!(admitted.owner, owner);
                debug_assert_eq!(admitted.card, card);
                debug_assert_eq!(admitted.generation, object.generation);
                match destination {
                    OutsideAdmissionDestination::Hand => {
                        debug_assert_eq!(admitted.zone, Zone::Hand);
                        if reveal_hand {
                            self.state.known_hand.push(object);
                        }
                    }
                    OutsideAdmissionDestination::Library => {
                        self.state.players[owner.index()].library.push(object.card);
                    }
                    OutsideAdmissionDestination::Exile => {
                        debug_assert_eq!(admitted.zone, Zone::Exile);
                        self.state.cards_exiled_this_turn = true;
                        self.queue_card_exile_triggers();
                    }
                }
            }
        }
    }
    /// Commit only if the selected slot and owned choice have not changed.
    /// False leaves the plan, pool, public knowledge and objects unchanged.
    pub(super) fn commit_outside_hand(&mut self) -> bool {
        if !self.outside_event_is_current() {
            return false;
        }
        let Some(state) = self.state.outside_game.as_mut() else {
            return false;
        };
        let Some(event) = state.pending_entry.clone() else {
            return false;
        };
        if !event.choices.is_empty()
            || !event.provider_choices.is_empty()
            || !event.self_choices.is_empty()
        {
            return false;
        }
        if event.destination == OutsideEntryDestination::Prevent {
            state.choice = None;
            state.pending_entry = None;
            self.record_outside_admission(OutsideAdmissionOutcome::Prevented {
                owner: event.owner,
                card: event.card,
            });
            return true;
        }
        let destination = match event.destination {
            OutsideEntryDestination::Hand => OutsideAdmissionDestination::Hand,
            OutsideEntryDestination::Exile => OutsideAdmissionDestination::Exile,
            OutsideEntryDestination::Prevent => unreachable!("prevented entry did not allocate"),
        };
        state.choice = None;
        state.pending_entry = None;
        let obscure = !event.reveal_hand && destination == OutsideAdmissionDestination::Hand;
        let card = state.take_card(event.owner, event.selected, obscure);
        self.admit_outside_card(event.owner, card, destination, event.reveal_hand);
        true
    }

    pub(super) fn reveal_outside_pool_card(&mut self, owner: Player, slot: u16) {
        let state = self.state.outside_game.as_mut().or_rollback("outside game");
        let known = &mut state.known[owner.index()];
        if !known.contains(&slot) {
            known.push(slot);
        }
    }

    pub(super) fn admit_companion(&mut self, owner: Player, slot: u16) {
        self.start_outside_choice_inner(owner, ChoiceKind::Companion, None, &[]);
        self.choose_outside_card(Selection::Pool(slot));
    }

    pub(super) fn admit_revealed_outside_to_hand(&mut self, owner: Player, origin: u64, slot: u16) {
        self.start_outside_choice_inner(owner, ChoiceKind::PublicOne, Some(origin), &[]);
        self.choose_outside_card(Selection::Pool(slot));
    }

    pub(super) fn admit_revealed_outside_to_library(&mut self, owner: Player, slot: u16) {
        let state = self.state.outside_game.as_mut().or_rollback("outside game");
        let card = state.take_card(owner, Selection::Pool(slot), false);
        self.admit_outside_card(owner, card, OutsideAdmissionDestination::Library, false);
    }

    pub(super) fn allocate_outside_play_object(&mut self, owner: Player, card: Card) -> ObjectRef {
        self.allocate_outside_card_object(owner, card, Zone::Outside)
    }

    fn admit_outside_card(
        &mut self,
        owner: Player,
        card: Card,
        destination: OutsideAdmissionDestination,
        reveal_hand: bool,
    ) -> ObjectRef {
        let zone = match destination {
            OutsideAdmissionDestination::Hand => Zone::Hand,
            OutsideAdmissionDestination::Exile => Zone::Exile,
            OutsideAdmissionDestination::Library => Zone::Library,
        };
        let object = self.allocate_outside_card_object(owner, card, zone);
        self.record_outside_admission(OutsideAdmissionOutcome::Entered {
            owner,
            card,
            object,
            destination,
            reveal_hand,
        });
        object
    }

    fn allocate_outside_card_object(&mut self, owner: Player, card: Card, zone: Zone) -> ObjectRef {
        let id = CardId::try_from(self.state.objects.len()).capacity("object slots exhausted");
        self.state.objects.push(Object {
            card,
            copy_kind: CopyKind::None,
            owner,
            controller: owner,
            zone,
            generation: 0,
            phased_out_under: None,
            phased_out_indirectly: false,
            tapped: false,
            summoning_sick: false,
            flashback: false,
            entered_from_cast_spell: false,
            entered_kicked: false,
            cast_marker: None,
            damage: 0,
            damaged_this_turn: false,
            dealt_damage_this_turn: false,
            targeted_this_turn_by: 0,
            exerted_this_turn: false,
            dealt_damage_this_incarnation: false,
            dealt_combat_damage_this_incarnation: false,
            deathtouch_since_sba: false,
            growth: Stats::default(),
            gained_keywords: Keywords::NONE,
            counters: InitialCounters::default(),
            used_abilities: 0,
            loyalty_usage: LoyaltyUsage::UNUSED,
            class_level: 1,
            attached_to: None,
            attached_to_player: None,
        });
        self.object_ref(id)
    }
}
