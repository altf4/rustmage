//! Typed graveyard-event replacements and rare owned competing-effect choices.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{StaticAbilityFragment, ZoneReplacementRule};
use std::{collections::BTreeMap, sync::Arc};

#[cfg(feature = "test-support")]
thread_local! {
    static GRANTED_MADNESS_PROVIDER_ROWS: std::cell::Cell<usize> = const {
        std::cell::Cell::new(0)
    };
    static HAND_GRAVEYARD_PROVIDER_ROWS: std::cell::Cell<usize> = const {
        std::cell::Cell::new(0)
    };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_granted_madness_provider_rows() -> usize {
        GRANTED_MADNESS_PROVIDER_ROWS.replace(0)
    }

    pub fn take_hand_graveyard_provider_rows() -> usize {
        HAND_GRAVEYARD_PROVIDER_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn affected_player(before: &ObjectView) -> Player {
    match before.zone {
        Zone::Battlefield | Zone::Stack => before.controller,
        _ => before.owner,
    }
}

// Both payment previews and actual discards must account for the initial
// exile. The madness trigger resolves after costs have been paid.
pub(super) fn discard_with_madness(card: Card) -> bool {
    legality_work::rows(card.triggers())
        .iter()
        .any(|trigger| trigger.condition.event() == TriggerCondition::Madness)
}

pub(super) fn discard_with_granted_madness<W: CharacteristicWorld + ?Sized>(
    world: &W,
    card: CardId,
) -> bool {
    world.object(card).zone == Zone::Hand && has_granted_madness(world, card)
}

/// Searches and targeting also see the grant where no discard can occur.
pub(super) fn has_granted_madness<W: CharacteristicWorld + ?Sized>(
    world: &W,
    card: CardId,
) -> bool {
    let object = world.object(card);
    object.zone != Zone::Battlefield
        && object.is_card()
        && characteristic_layers::creature_kind(world, card)
        && ability_evaluation::owned_vampire_madness(world, object.owner, || {
            let grants_madness = |fragment: &StaticAbilityFragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::GrantMadnessToOwnedVampireCreatures
                )
            };
            world.static_sources().iter().any(|&id| {
                #[cfg(feature = "test-support")]
                GRANTED_MADNESS_PROVIDER_ROWS.set(GRANTED_MADNESS_PROVIDER_ROWS.get() + 1);
                let source = world.object(id);
                source.zone == Zone::Battlefield
                    && source.controller == object.owner
                    && source.card.static_fragments().any(grants_madness)
                    && world.fragment_available(id, grants_madness)
            })
        })
        && world.subtypes(card).has(world.definition(card), "Vampire")
}

/// The graveyard replacements that can affect a card discarded from a hand.
/// Freeze this once before sampling the individual moves in a discard batch.
pub(super) fn hand_graveyard_providers<W: CharacteristicWorld + ?Sized>(world: &W) -> Vec<CardId> {
    world
        .static_sources()
        .iter()
        .copied()
        .filter(|&id| {
            #[cfg(feature = "test-support")]
            HAND_GRAVEYARD_PROVIDER_ROWS.set(HAND_GRAVEYARD_PROVIDER_ROWS.get() + 1);
            let source = world.object(id);
            source.zone == Zone::Battlefield
                && matches!(
                    source.card.zone_replacement(),
                    Some(
                        ZoneReplacementRule::ExileAllCardsAndTokens
                            | ZoneReplacementRule::ExileControllerGraveyard
                            | ZoneReplacementRule::ExileControllerGraveyardCyclingCards
                            | ZoneReplacementRule::ExileOpponentGraveyardCards
                            | ZoneReplacementRule::ExileOpponentCreatureCards
                            | ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked
                            | ZoneReplacementRule::ExileInstantSorceryCards
                    )
                )
        })
        .collect()
}

pub(super) fn has_available_cycling<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    world.definition(id).has_cycling() && world.printed_abilities_available(id)
}

/// Check resolved replacements and granted abilities in the live or projected pre-move world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn exile_on_battlefield_exit<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
    requested: Zone,
) -> bool {
    if matches!(requested, Zone::Battlefield | Zone::Exile | Zone::PhasedOut)
        || world.object(object.card).zone != Zone::Battlefield
    {
        return false;
    }
    if world.game().marked_for_exile_on_exit(object) {
        return true;
    }
    let Some(rows) = &world.game().state.self_granted_abilities else {
        return false;
    };
    let mut grants = rows.iter().filter(|grant| {
        grant.recipient == object
            && (grant.kind == SelfGrantedAbilityKind::ExileOnLeavingBattlefield
                || requested == Zone::Graveyard
                    && grant.kind == SelfGrantedAbilityKind::ExileOnDeath)
            && grant
                .expires_turn
                .is_none_or(|turn| turn == world.game().state.turn)
    });
    let Some(first) = grants.next() else {
        return false;
    };
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    std::iter::once(first)
        .chain(grants)
        .any(|grant| query.self_grant_available(object, grant.timestamp))
}

/// CR 400.3 and 108.4: the graveyard belongs to the owner, while only
/// spells and permanents have a distinct former controller.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn opponent_graveyard_card_matches(
    rule: ZoneReplacementRule,
    provider: Player,
    owner: Player,
    former_controller: Player,
    from: Zone,
    is_card: bool,
) -> bool {
    is_card
        && owner != provider
        && match rule {
            ZoneReplacementRule::ExileOpponentGraveyardCards => true,
            ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked => {
                !matches!(from, Zone::Battlefield | Zone::Stack) || former_controller != provider
            }
            _ => false,
        }
}

pub use rustmage_actions::ZoneReplacementKind;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ZoneRevealView {
    pub card: Card,
    pub owner: Player,
    pub from: Zone,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ZoneReplacementPickView {
    pub object: ObjectRef,
    pub player: Player,
    pub effect: ZoneReplacementKind,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ZoneReplacementChoiceView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    pub owner: Player,
    pub from: Zone,
    pub choices: Vec<ZoneReplacementKind>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prior_public_choices: Vec<ZoneReplacementPickView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ZoneRequest {
    object: ObjectRef,
    requested: Zone,
    affected: Player,
    public: bool,
    view: ZoneReplacementChoiceView,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ZonePick {
    object: ObjectRef,
    requested: Zone,
    effect: ZoneReplacementKind,
    player: Player,
    public: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Request {
    Zone(ZoneRequest),
    GameLoss(GameLossReplacementChoice),
    LifeGain(LifeGainReplacementChoice),
    LifeLoss(LifeLossChoice),
    MeldOrder(MeldOrderingChoice),
    MergeOrder(MergeOrderingChoice),
    DiscardLibraryOrder {
        player: Player,
        remaining: SharedVec<ObjectRef>,
    },
    ManaExpiry {
        player: Player,
        mask: u8,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GameLossReplacementChoice {
    pub player: Player,
    pub sources: Vec<ObjectRef>,
    /// The single source also has a competing state-based move to its graveyard.
    pub choosing_destination: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Zone(ZonePick),
    GameLoss {
        player: Player,
        source: ObjectRef,
        exile: Option<bool>,
    },
    ManaExpiry {
        player: Player,
        mask: u8,
        output: usize,
    },
    DiscardLibraryOrder {
        player: Player,
        object: ObjectRef,
    },
    MeldOrder {
        permanent: ObjectRef,
        destination: Zone,
        first: ObjectRef,
    },
    Life {
        player: Player,
        amount: i128,
        source: ObjectRef,
        ability: u16,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
enum Selection {
    Zone(ZoneReplacementKind),
    DiscardLibraryOrder(ObjectRef),
    GameLossSource(ObjectRef),
    GameLossDestination(bool),
    ManaExpiry(usize),
    Life { source: ObjectRef, ability: u16 },
    MeldOrder { first: ObjectRef },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Base {
    state: Box<State>,
    bytes: usize,
    actor: Player,
    action: Action,
    picks: SharedVec<Pick>,
    stream_changes: legality_work::Rows<(usize, search_game::StreamChange)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Choice {
    base: Base,
    request: Request,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Replay {
    base: Base,
    next: usize,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ZoneState {
    pub dream_exiles: legality_work::Rows<DreamExileView>,
    choice: Option<Box<Choice>>,
    replay: Option<Box<Replay>>,
    reveals: SharedVec<ZoneRevealView>,
    /// Lasting, source-independent replacements created by resolving effects.
    exile_on_exit: SharedVec<ObjectRef>,
    graveyard_exile_spells: SharedVec<ObjectRef>,
    graveyard_bottom_spells: SharedVec<ObjectRef>,
    pub(super) plot_spells: SharedVec<ObjectRef>,
    spell_resolution_returns: Option<Arc<SpellResolutionReturns>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SpellResolutionReturn {
    pub trigger: Arc<SpellView>,
    pub ability: u16,
}

type SpellResolutionReturns = BTreeMap<ObjectRef, SharedVec<SpellResolutionReturn>>;

/// A checkpoint fixture for conservative schema projection tests.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn test_checkpoint(state: State, object: ObjectRef, owner: Player) -> ZoneState {
    ZoneState {
        choice: Some(Box::new(Choice {
            base: Base {
                state: Box::new(state),
                bytes: 0,
                actor: owner,
                action: Action::Pass,
                picks: SharedVec::default(),
                stream_changes: Default::default(),
            },
            request: Request::Zone(ZoneRequest {
                object,
                requested: Zone::Graveyard,
                affected: owner,
                public: false,
                view: ZoneReplacementChoiceView {
                    card: Some(Card::Forest),
                    owner,
                    from: Zone::Hand,
                    choices: vec![ZoneReplacementKind::Prevent],
                    prior_public_choices: Vec::new(),
                },
            }),
        })),
        ..ZoneState::default()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default)]
pub(super) struct FrozenRules {
    /// CR 731.3e: a replacement limited to cards can affect only the
    /// physical components beneath a token. Keep the pre-departure witnesses.
    pub card_components: Option<Box<FrozenRules>>,
    /// An explicit cost payer chooses the order of a melded permanent's exile.
    pub meld_exiler: Option<Player>,
    pub dream: Option<DreamExileView>,
    pub rebound: Option<Player>,
    pub return_to_hand: bool,
    pub resolution_returns: Vec<u64>,
    pub plot: bool,
    pub resolution_face: Option<(Player, CastFace)>,
    pub prevent: bool,
    /// Staged entries already checked prohibitions in the pre-entry world.
    pub prevalidated_entry: bool,
    pub exile_on_entry: bool,
    pub shuffle_self: bool,
    pub shuffle_spell: bool,
    pub exile_spell: bool,
    pub exile_for_extra_turn: bool,
    pub exile_on_battlefield_exit: bool,
    pub bottom_spell: bool,
    pub discard_to_battlefield: bool,
    pub reveal_discard_to_library_top: bool,
    pub madness: bool,
    pub granted_madness: bool,
    pub reflexive_exiles: Vec<(u16, ObjectView)>,
    pub linked_graveyard_exiles: Vec<LinkedGraveyardExile>,
    pub token_exiles: legality_work::Rows<(ObjectRef, Player, Card)>,
    pub countered_graveyard_exiles: Vec<(ObjectRef, CounterKind, u16)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LinkedGraveyardExile {
    pub source: ObjectRef,
    pub ability_origin: Option<u64>,
    pub life_gain: Option<(Player, u8)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ZoneShuffle {
    Plain,
    Reveal,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ZoneMoveCompletion {
    ExileCardComponents(Option<LinkedGraveyardExile>),
    Dream,
    Rebound(Player),
    SpellResolutionReturn(u64),
    Plot,
    Adventure(Player),
    LibraryBottom,
    RevealDiscardToLibraryTop,
    LinkedGraveyardExile(LinkedGraveyardExile),
    ExileCreateToken(Player, Card),
    ExileWithCounter(CounterKind, u16),
    ExileForExtraTurn,
    Madness,
    GrantedMadness,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Plan {
    pub completion: Option<ZoneMoveCompletion>,
    pub token_sources: Option<replacements::FrozenTokenSources>,
    pub destination: Zone,
    pub prevented: bool,
    pub shuffle: Option<ZoneShuffle>,
    pub reflexive: Option<(u16, Box<ObjectView>)>,
    pub meld_companion_first: bool,
    pub merge_order: Option<Box<legality_work::Rows<ObjectRef>>>,
    /// An insertion index measured from the bottom of the library.
    pub library_index: Option<usize>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Plan {
    pub(super) fn card_destination(&self) -> Zone {
        if matches!(
            self.completion,
            Some(ZoneMoveCompletion::ExileCardComponents(_))
        ) {
            Zone::Exile
        } else {
            self.destination
        }
    }
    pub(super) fn unreplaced(destination: Zone) -> Self {
        Self {
            completion: None,
            destination,
            prevented: false,
            shuffle: None,
            reflexive: None,
            meld_companion_first: false,
            merge_order: None,
            library_index: None,
            token_sources: None,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ZoneState {
    // A replacement choice resumes by replaying the original action. The
    // interrupted state may have already moved the announcement out of State.
    pub(super) fn choice_checkpoint(&self) -> Option<&State> {
        Some(&self.choice.as_ref()?.base.state)
    }

    // Choices and replays own checkpoints; passive reveals and object links do not.
    pub(super) fn has_checkpoint(&self) -> bool {
        self.choice.is_some() || self.replay.is_some()
    }
    #[cfg(feature = "test-support")]
    pub(super) fn schema191_passive_safe(&self, new_card: impl Fn(Card) -> bool) -> bool {
        !self.has_checkpoint() && self.reveals.iter().all(|view| !new_card(view.card))
    }
    // A choice resumes by rerunning the original action. An earlier random
    // event must replay unchanged, even when the same action suspends again.
    pub(super) fn change_stream_at_choice(&mut self, change: search_game::StreamChange) {
        if let Some(choice) = &mut self.choice {
            let base = &mut choice.base;
            base.stream_changes.push((base.picks.len(), change));
        }
    }
    pub fn bytes(&self) -> usize {
        let base_bytes = |base: &Base| {
            base.bytes
                + base.picks.len() * std::mem::size_of::<Pick>()
                + std::mem::size_of_val(base.stream_changes.as_slice())
                + match &base.action {
                    Action::Activate {
                        counter_payment, ..
                    }
                    | Action::ActivateMana {
                        counter_payment, ..
                    }
                    | Action::ActivateBorrowedMana {
                        counter_payment, ..
                    }
                    | Action::ActivateGraveyardBorrowedMana {
                        counter_payment, ..
                    }
                    | Action::ActivateInheritedMana {
                        counter_payment, ..
                    }
                    | Action::AnnounceBorrowedMana {
                        counter_payment, ..
                    }
                    | Action::AnnounceGraveyardBorrowedMana {
                        counter_payment, ..
                    }
                    | Action::AnnounceInheritedMana {
                        counter_payment, ..
                    }
                    | Action::AnnounceBorrowedAbility {
                        counter_payment, ..
                    }
                    | Action::AnnounceGraveyardBorrowedAbility {
                        counter_payment, ..
                    }
                    | Action::AnnounceInheritedAbility {
                        counter_payment, ..
                    }
                    | Action::BeginActivate {
                        counter_payment, ..
                    }
                    | Action::AnnounceActivate {
                        counter_payment, ..
                    }
                    | Action::AnnounceMana {
                        counter_payment, ..
                    } => counter_payment.owned_bytes(),
                    _ => 0,
                }
        };
        std::mem::size_of::<Self>()
            + self.reveals.len() * std::mem::size_of::<ZoneRevealView>()
            + (self.graveyard_exile_spells.len()
                + self.graveyard_bottom_spells.len()
                + self.exile_on_exit.len())
                * std::mem::size_of::<ObjectRef>()
            + self.plot_spells.len() * std::mem::size_of::<ObjectRef>()
            + self.spell_resolution_returns.as_ref().map_or(0, |groups| {
                groups
                    .values()
                    .flatten()
                    .map(|entry| {
                        std::mem::size_of::<SpellResolutionReturn>()
                            + std::mem::size_of::<SpellView>()
                            + entry.trigger.owned_bytes()
                    })
                    .sum()
            })
            + self.dream_exiles.len() * std::mem::size_of::<DreamExileView>()
            + self.choice.as_ref().map_or(0, |c| {
                std::mem::size_of::<Choice>()
                    + base_bytes(&c.base)
                    + match &c.request {
                        Request::Zone(request) => {
                            request.view.choices.len() * std::mem::size_of::<ZoneReplacementKind>()
                        }
                        Request::GameLoss(request) => {
                            std::mem::size_of_val(request.sources.as_slice())
                        }
                        Request::LifeLoss(request) => {
                            request.effects.len() * std::mem::size_of::<LifeLossEffect>()
                        }
                        Request::LifeGain(request) => {
                            request.effects.len() * std::mem::size_of::<LifeGainReplacementEffect>()
                        }
                        Request::MergeOrder(r) => std::mem::size_of_val(r.components.as_slice()),
                        Request::DiscardLibraryOrder { remaining, .. } => {
                            remaining.len() * std::mem::size_of::<ObjectRef>()
                        }
                        Request::MeldOrder(_) | Request::ManaExpiry { .. } => 0,
                    }
            })
            + self
                .replay
                .as_ref()
                .map_or(0, |r| std::mem::size_of::<Replay>() + base_bytes(&r.base))
    }
}
#[cfg(feature = "test-support")]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
thread_local! {
    pub(super) static TEST_INVALIDATE_STAGED_COST: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_FAKE_ENTRY_LIFE: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_REDIRECT_EXILE_TO_BATTLEFIELD: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_REDIRECT_ENTRY_TO_EXILE: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_EXILE_INSTEAD_OF_HAND: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_PREVENT_ZONE_MOVE: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_PREVENT_PROVIDER: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn card_provides_prevention(card: Card) -> bool {
    card.static_fragments().any(|fragment| {
        matches!(
            fragment,
            crate::cards::StaticAbilityFragment::PreventControlledPermanentGraveyardMove
        )
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_stack_zone_replacements(&mut self, item: &SpellView) {
        if item.kind != StackKind::Spell || item.is_copy {
            return;
        }
        let (Some(cast), Some(source)) = (item.cast, item.source) else {
            return;
        };
        if cast.origin == Zone::Graveyard && source.card.has_aftermath() {
            self.mark_exile_on_exit(source.object);
        }
        if source.card.keywords().contains(Keywords::REBOUND) {
            self.state.zone_rules.get_or_insert_default();
        }
        if cast.bottom_on_graveyard
            || self
                .state
                .resolution_free_casts
                .as_ref()
                .is_some_and(|offer| {
                    offer.pending_cast.is_some_and(|(id, _)| id == item.id)
                        && offer.paid.is_some_and(|paid| paid.bottom_on_graveyard)
                })
        {
            let rows = &mut self
                .state
                .zone_rules
                .get_or_insert_default()
                .graveyard_bottom_spells;
            if !rows.contains(&source.object) {
                rows.push(source.object);
            }
        }
        if cast.exile_on_graveyard {
            let rows = &mut self
                .state
                .zone_rules
                .get_or_insert_default()
                .graveyard_exile_spells;
            if !rows.contains(&source.object) {
                rows.push(source.object);
            }
        } else if matches!(cast.face, CastFace::Adventure | CastFace::Omen)
            && self.state.objects[source.id as usize].flashback
        {
            // Competing stack-exit and spell-face replacements need action replay.
            self.state.zone_rules.get_or_insert_default();
        }
    }
    pub(super) fn marked_for_exile_on_exit(&self, object: ObjectRef) -> bool {
        let Some(rules) = &self.state.zone_rules else {
            return false;
        };
        let rows = &rules.exile_on_exit;
        !rows.is_empty()
            && ability_evaluation::stack_exile_on_exit_mark(self, object).unwrap_or_else(|| {
                legality_work::stack_spell_batch_rows(rows.len());
                rows.contains(&object)
            })
    }

    pub(super) fn stack_exile_on_exit_marks(&self) -> &[ObjectRef] {
        self.state
            .zone_rules
            .as_ref()
            .map_or(&[], |rules| rules.exile_on_exit.as_slice())
    }

    pub(super) fn mark_exile_on_exit(&mut self, object: ObjectRef) {
        let rows = &mut self.state.zone_rules.get_or_insert_default().exile_on_exit;
        if !rows.contains(&object) {
            rows.push(object);
        }
    }

    pub(super) fn mark_spell_resolution_return(&mut self, item: &SpellView, ability: u16) {
        let Some(spell) = self.live_cast_spell(item) else {
            return;
        };
        let card = &self.state.objects[spell.card as usize];
        if card.zone != Zone::Stack
            || self.object_ref(spell.card) != spell
            || !card.is_card()
            || card.owner != item.controller
        {
            return;
        }
        let groups = self
            .state
            .zone_rules
            .get_or_insert_default()
            .spell_resolution_returns
            .get_or_insert_default();
        Arc::make_mut(groups)
            .entry(spell)
            .or_default()
            .push(SpellResolutionReturn {
                trigger: Arc::new(item.clone()),
                ability,
            });
    }

    pub(super) fn spell_resolution_return_ids(&self, spell: ObjectRef) -> Vec<u64> {
        self.state
            .zone_rules
            .as_ref()
            .and_then(|rules| rules.spell_resolution_returns.as_ref()?.get(&spell))
            .map_or_else(Vec::new, |entries| {
                entries.iter().map(|entry| entry.trigger.id).collect()
            })
    }

    /// Retire exact marks after planning the whole sweep, while preserving
    /// unrelated or prevented moves and the ordered keyed return receipts.
    pub(super) fn forget_stack_zone_replacement_marks(
        &mut self,
        departed: impl Fn(ObjectRef) -> bool,
    ) {
        if let Some(rules) = &mut self.state.zone_rules {
            legality_work::stack_spell_batch_rows(rules.dream_exiles.len());
            rules.dream_exiles.retain(|mark| !departed(mark.object));
            for rows in [
                &mut rules.exile_on_exit,
                &mut rules.graveyard_exile_spells,
                &mut rules.graveyard_bottom_spells,
                &mut rules.plot_spells,
            ] {
                legality_work::stack_spell_batch_rows(rows.len());
                rows.retain(|reference| !departed(*reference));
            }
        }
    }

    pub(super) fn forget_object_zone_replacements(
        &mut self,
        object: ObjectRef,
        completion: Option<ZoneMoveCompletion>,
        stack_departures_prepared: bool,
    ) -> Option<SpellResolutionReturn> {
        if !stack_departures_prepared {
            self.forget_dream_exile(object);
        }
        if let Some(rules) = &mut self.state.zone_rules {
            if !stack_departures_prepared {
                for rows in [
                    &mut rules.exile_on_exit,
                    &mut rules.graveyard_exile_spells,
                    &mut rules.graveyard_bottom_spells,
                    &mut rules.plot_spells,
                ] {
                    legality_work::stack_spell_batch_rows(rows.len());
                    if rows.contains(&object) {
                        rows.retain(|reference| *reference != object);
                    }
                }
            }
            if let Some(groups) = &mut rules.spell_resolution_returns
                && groups.contains_key(&object)
            {
                let entries = Arc::make_mut(groups)
                    .remove(&object)
                    .or_rollback("spell return group");
                if groups.is_empty() {
                    rules.spell_resolution_returns = None;
                }
                if let Some(ZoneMoveCompletion::SpellResolutionReturn(trigger)) = completion {
                    return Some(
                        entries
                            .into_iter()
                            .find(|entry| entry.trigger.id == trigger)
                            .or_rollback("selected spell resolution return"),
                    );
                }
            }
        }
        None
    }
    pub(super) fn stack_graveyard_exile(&self, object: ObjectRef) -> bool {
        self.state
            .zone_rules
            .as_ref()
            .is_some_and(|rules| rules.graveyard_exile_spells.contains(&object))
    }

    pub(super) fn stack_graveyard_bottom(&self, object: ObjectRef) -> bool {
        self.state
            .zone_rules
            .as_ref()
            .is_some_and(|rules| rules.graveyard_bottom_spells.contains(&object))
    }

    pub(super) fn register_zone_rule_card(&mut self, card: Card) {
        if card.zone_replacement().is_some()
            || card_provides_prevention(card)
            || life_gain::can_double(card)
            || life_loss::provides_transform(card)
        {
            self.state.zone_rules.get_or_insert_default();
        }
    }
    pub(super) fn record_zone_reveal(&mut self, card: Card, owner: Player, from: Zone) {
        self.state
            .zone_rules
            .get_or_insert_default()
            .reveals
            .push(ZoneRevealView { card, owner, from });
    }
    pub(super) fn clear_zone_reveals(&mut self) {
        if let Some(rules) = &mut self.state.zone_rules {
            rules.reveals.clear();
        }
    }
    pub(super) fn zone_reveals(&self) -> Vec<ZoneRevealView> {
        self.state
            .zone_rules
            .as_ref()
            .map_or_else(Vec::new, |r| r.reveals.to_vec())
    }
    pub(super) fn zone_choice_view(&self, viewer: Player) -> Option<ZoneReplacementChoiceView> {
        if !matches!(self.state.pending, Pending::ZoneReplacement { .. }) {
            return None;
        }
        let choice = self.state.zone_rules.as_ref()?.choice.as_ref()?;
        let Request::Zone(request) = &choice.request else {
            return None;
        };
        self.shares_information(viewer, request.affected).then(|| {
            let mut view = request.view.clone();
            view.prior_public_choices = choice
                .base
                .picks
                .iter()
                .filter_map(|pick| {
                    let Pick::Zone(pick) = pick else {
                        return None;
                    };
                    pick.public.then_some(ZoneReplacementPickView {
                        object: pick.object,
                        player: pick.player,
                        effect: pick.effect,
                    })
                })
                .collect();
            view
        })
    }
    pub(super) fn game_loss_choice_view(
        &self,
        viewer: Player,
    ) -> Option<GameLossReplacementChoice> {
        let Request::GameLoss(request) = &self.state.zone_rules.as_ref()?.choice.as_ref()?.request
        else {
            return None;
        };
        self.shares_information(viewer, request.player)
            .then(|| request.clone())
    }
    pub(super) fn life_gain_choice_view(
        &self,
        viewer: Player,
    ) -> Option<LifeGainReplacementChoice> {
        if !matches!(self.state.pending, Pending::LifeGainReplacement { .. }) {
            return None;
        }
        let choice = self.state.zone_rules.as_ref()?.choice.as_ref()?;
        let Request::LifeGain(request) = &choice.request else {
            return None;
        };
        self.shares_information(viewer, request.player)
            .then(|| request.clone())
    }
    pub(super) fn life_loss_choice_view(&self, viewer: Player) -> Option<LifeLossChoice> {
        if !matches!(self.state.pending, Pending::LifeLossReplacement { .. }) {
            return None;
        }
        let choice = self.state.zone_rules.as_ref()?.choice.as_ref()?;
        let Request::LifeLoss(request) = &choice.request else {
            return None;
        };
        self.shares_information(viewer, request.player)
            .then(|| request.clone())
    }
    pub(super) fn meld_ordering_view(&self, viewer: Player) -> Option<MeldOrderingChoice> {
        if !matches!(self.state.pending, Pending::MeldOrdering { .. }) {
            return None;
        }
        let choice = self.state.zone_rules.as_ref()?.choice.as_ref()?;
        let Request::MeldOrder(request) = &choice.request else {
            return None;
        };
        self.shares_information(viewer, request.player)
            .then_some(*request)
    }
    pub(super) fn merge_ordering_view(&self, viewer: Player) -> Option<MergeOrderingChoice> {
        let choice = self.state.zone_rules.as_ref()?.choice.as_ref()?;
        let Request::MergeOrder(request) = &choice.request else {
            return None;
        };
        self.shares_information(viewer, request.player)
            .then(|| request.clone())
    }
    pub(super) fn ordered_event_choice_actions(
        &self,
        mut emit: impl FnMut(Action) -> bool,
    ) -> bool {
        let choice = match match self.state.zone_rules.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .choice
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        match &choice.request {
            Request::Zone(request) => request
                .view
                .choices
                .iter()
                .any(|&effect| emit(Action::ChooseZoneReplacement { effect })),
            Request::GameLoss(request) if request.choosing_destination => {
                emit(Action::ChooseGameLossDestination { exile: true })
                    || emit(Action::ChooseGameLossDestination { exile: false })
            }
            Request::GameLoss(request) => request
                .sources
                .iter()
                .copied()
                .any(|source| emit(Action::ChooseGameLossReplacement { source })),
            Request::MeldOrder(request) => request
                .components
                .into_iter()
                .any(|first| emit(Action::ChooseMeldOrder { first })),
            Request::DiscardLibraryOrder { remaining, .. } => remaining
                .iter()
                .any(|&object| emit(Action::OrderDiscardedLibraryTop { object })),
            Request::MergeOrder(request) => request
                .components
                .iter()
                .any(|&first| emit(Action::ChooseMergeOrder { first })),
            Request::ManaExpiry { mask, .. } => {
                ChoiceColor::ALL.into_iter().any(|color| {
                    mask & (1 << color.index()) != 0
                        && emit(Action::ChooseManaExpiryReplacement { color })
                }) || (mask & ManaProduction::COLORLESS_MASK != 0
                    && emit(Action::ChooseColorlessManaExpiryReplacement))
            }
            Request::LifeLoss(request) => request.effects.iter().any(|effect| {
                emit(Action::ChooseReplacement {
                    source: effect.source,
                    ability: effect.ability,
                })
            }),
            Request::LifeGain(request) => request.effects.iter().any(|effect| {
                emit(Action::ChooseReplacement {
                    source: effect.source,
                    ability: effect.ability,
                })
            }),
        }
    }
    /// Project a single deterministic event. An ordered replacement, meld,
    /// or other decision can only be made during a real action.
    pub(super) fn visit_projected_event(
        &self,
        apply: &dyn Fn(&mut Game),
        emit: &mut dyn FnMut(&Game) -> bool,
    ) -> bool {
        auto_tap::limits::manual_only();
        let mut branch = self.clone();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| apply(&mut branch))) {
            Ok(()) => emit(&branch),
            Err(request) if request.is::<Request>() => false,
            Err(other) => std::panic::resume_unwind(other),
        }
    }
    fn next_ordered_pick(&mut self) -> Option<Pick> {
        let replay = self.state.zone_rules.as_mut()?.replay.as_mut()?;
        let pick = *replay.base.picks.get(replay.next)?;
        let change = replay
            .base
            .stream_changes
            .iter()
            .rev()
            .find(|(index, _)| *index == replay.next)
            .map(|(_, change)| *change);
        replay.next += 1;
        if let Some(change) = change {
            self.state.change_stream(change);
        }
        Some(pick)
    }
    pub(super) fn choose_destruction_replacement(
        &mut self,
        id: CardId,
        choices: Vec<ZoneReplacementKind>,
    ) -> ZoneReplacementKind {
        let object = self.object_ref(id);
        if let Some(pick) = self.next_ordered_pick() {
            let Pick::Zone(pick) = pick else {
                unreachable!("exact destruction replay prefix");
            };
            assert_eq!((pick.object, pick.requested), (object, Zone::Graveyard));
            assert!(choices.contains(&pick.effect));
            return pick.effect;
        }
        let before = &self.state.objects[id as usize];
        let request = Request::Zone(ZoneRequest {
            object,
            requested: Zone::Graveyard,
            affected: before.controller,
            public: true,
            view: ZoneReplacementChoiceView {
                card: Some(before.card),
                owner: before.owner,
                from: Zone::Battlefield,
                choices,
                prior_public_choices: Vec::new(),
            },
        });
        std::panic::resume_unwind(Box::new(request));
    }
    pub(super) fn select_mana_expiry_replacement(&mut self, player: Player, mask: u8) -> usize {
        if let Some(pick) = self.next_ordered_pick() {
            let Pick::ManaExpiry {
                player: chooser,
                mask: choices,
                output,
            } = pick
            else {
                unreachable!("exact mana expiry replacement replay prefix");
            };
            assert_eq!((chooser, choices), (player, mask));
            return output;
        }
        std::panic::resume_unwind(Box::new(Request::ManaExpiry { player, mask }));
    }

    pub(super) fn select_life_loss_replacement(
        &mut self,
        player: Player,
        amount: i128,
        effects: &[LifeLossEffect],
    ) -> usize {
        if let Some((source, ability)) = self.replay_life_effect(player, amount) {
            return effects
                .iter()
                .position(|e| (e.source, e.ability) == (source, ability))
                .or_rollback("live life loss replacement");
        }
        std::panic::resume_unwind(Box::new(Request::LifeLoss(LifeLossChoice {
            player,
            amount,
            effects: effects.to_vec(),
        })));
    }
    fn replay_life_effect(&mut self, player: Player, amount: i128) -> Option<(ObjectRef, u16)> {
        let Pick::Life {
            player: chooser,
            amount: before,
            source,
            ability,
        } = self.next_ordered_pick()?
        else {
            unreachable!("exact life event replay prefix")
        };
        assert_eq!((chooser, before), (player, amount));
        Some((source, ability))
    }
    pub(super) fn select_life_gain_replacement(
        &mut self,
        player: Player,
        amount: i128,
        effects: &[LifeGainReplacementEffect],
    ) -> usize {
        if let Some((source, ability)) = self.replay_life_effect(player, amount) {
            return effects
                .iter()
                .position(|effect| effect.source == source && effect.ability == ability)
                .or_rollback("live life gain replacement");
        }
        std::panic::resume_unwind(Box::new(Request::LifeGain(LifeGainReplacementChoice {
            player,
            amount,
            effects: effects.to_vec(),
        })));
    }
    pub(super) fn freeze_zone_rules(
        &self,
        before: &ObjectView,
        requested: Zone,
        discard_cause: Option<Player>,
    ) -> FrozenRules {
        self.freeze_zone_rules_with_cycling(before, requested, discard_cause, false, None)
    }

    fn freeze_zone_rules_with_cycling(
        &self,
        before: &ObjectView,
        requested: Zone,
        discard_cause: Option<Player>,
        cycled: bool,
        discard_providers: Option<&[CardId]>,
    ) -> FrozenRules {
        let prevent = self.zone_move_prevented(before.reference, requested);
        let exile_on_battlefield_exit =
            exile_on_battlefield_exit(self, before.reference, requested);
        if requested != Zone::Graveyard {
            return FrozenRules {
                prevent,
                exile_on_battlefield_exit,
                ..FrozenRules::default()
            };
        }
        // A face-down card in exile has no characteristics or abilities
        // (CR 406.3a). Its owner, object class, and movement are still known.
        let hidden = before.zone == Zone::Exile && self.exiled_face_down(before.reference);
        let own = if hidden {
            None
        } else {
            before.card.zone_replacement().filter(|_| {
                before.zone != Zone::Battlefield || self.printed_abilities_available(before.id)
            })
        };
        let object = &self.state.objects[before.id as usize];
        let is_card = object.is_card();
        let mixed_token = before.is_token()
            && self
                .merged_permanent(before.reference)
                .is_some_and(|row| row.components.iter().any(|part| !part.token));
        let mut card_components = None;
        let card_or_token = !object.is_spell_copy() || before.is_token();
        let spell = !hidden && before.kinds & 12 != 0 && !before.is_token() && card_or_token;
        let creature_departure = before.zone == Zone::Battlefield && before.is_creature();
        let mut exile_from_providers = false;
        let mut token_exiles = Vec::new();
        let mut reflexive_exiles = Vec::new();
        let mut linked_graveyard_exiles = Vec::new();
        let mut countered_graveyard_exiles = Vec::new();
        if before.zone == Zone::Battlefield
            && let Some(ZoneReplacementRule::ExileSelfDeathWithCounters { kind, amount }) = own
        {
            countered_graveyard_exiles.push((before.reference, kind, amount));
        }
        let providers = discard_providers
            .map_or_else(|| self.state.static_sources.as_slice(), legality_work::rows);
        for &id in providers {
            let source = &self.state.objects[id as usize];
            let Some(rule) = source.card.zone_replacement() else {
                continue;
            };
            if source.zone != Zone::Battlefield || !self.printed_abilities_available(id) {
                continue;
            }
            let opposing_creature = creature_departure && source.controller != before.controller;
            let exile_cycling = rule == ZoneReplacementRule::ExileControllerGraveyardCyclingCards
                && source.controller == before.owner
                && !hidden
                && !cycled
                && has_available_cycling(self, before.id);
            if mixed_token && exile_cycling {
                let cards: &mut Box<FrozenRules> = card_components.get_or_insert_default();
                cards.exile_spell = true;
                continue;
            }
            if mixed_token
                && opponent_graveyard_card_matches(
                    rule,
                    source.controller,
                    before.owner,
                    before.controller,
                    before.zone,
                    true,
                )
            {
                let cards: &mut Box<FrozenRules> = card_components.get_or_insert_default();
                if rule == ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked {
                    let source = self.object_ref(id);
                    cards.linked_graveyard_exiles.push(LinkedGraveyardExile {
                        source,
                        ability_origin: self.copy_ability_origin(source),
                        life_gain: None,
                    });
                } else {
                    cards.exile_spell = true;
                }
                continue;
            }
            let matches_opponent_card = || {
                opponent_graveyard_card_matches(
                    rule,
                    source.controller,
                    before.owner,
                    before.controller,
                    before.zone,
                    is_card,
                )
            };
            let life_gain = match rule {
                ZoneReplacementRule::ExileOpposingCreatureDeath { ability }
                | ZoneReplacementRule::ExileOpposingNontokenCreatureDeath { ability }
                    if opposing_creature
                        && (!before.is_token()
                            || matches!(
                                rule,
                                ZoneReplacementRule::ExileOpposingCreatureDeath { .. }
                            )) =>
                {
                    reflexive_exiles.push((ability, self.object_view(id)));
                    continue;
                }
                ZoneReplacementRule::ExileOpposingCreatureDeathLinked if opposing_creature => None,
                ZoneReplacementRule::ExileOpposingNontokenCreatureDeathLinked { life }
                    if opposing_creature && !before.is_token() =>
                {
                    Some((source.controller, life))
                }
                ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(token)
                    if opposing_creature && !before.is_token() =>
                {
                    token_exiles.push((self.object_ref(id), source.controller, token));
                    continue;
                }
                ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(counter)
                    if opposing_creature && is_card && !before.is_token() =>
                {
                    countered_graveyard_exiles.push((self.object_ref(id), counter, 1));
                    continue;
                }
                ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked
                    if matches_opponent_card() =>
                {
                    None
                }
                _ => {
                    exile_from_providers |= match rule {
                        ZoneReplacementRule::ExileAllCardsAndTokens => card_or_token,
                        ZoneReplacementRule::ExileControllerGraveyard => {
                            card_or_token
                                && !before.card.is_emblem()
                                && source.controller == before.owner
                        }
                        ZoneReplacementRule::ExileControllerGraveyardCyclingCards => {
                            is_card && exile_cycling
                        }
                        ZoneReplacementRule::ExileInstantSorceryCards => spell,
                        ZoneReplacementRule::ExileOpposingCreatureDeathPlain => opposing_creature,
                        ZoneReplacementRule::ExileOpponentGraveyardCards => matches_opponent_card(),
                        ZoneReplacementRule::ExileOpponentCreatureCards => {
                            !hidden
                                && is_card
                                && before.owner != source.controller
                                && before.is_creature()
                        }
                        _ => false,
                    };
                    continue;
                }
            };
            let source = self.object_ref(id);
            linked_graveyard_exiles.push(LinkedGraveyardExile {
                source,
                ability_origin: self.copy_ability_origin(source),
                life_gain,
            });
        }
        FrozenRules {
            card_components,
            meld_exiler: None,
            dream: self.dream_resolution_mark(before.reference),
            rebound: None,
            return_to_hand: false,
            resolution_returns: Vec::new(),
            plot: false,
            resolution_face: None,
            prevent,
            prevalidated_entry: false,
            exile_on_entry: false,
            reflexive_exiles,
            linked_graveyard_exiles,
            token_exiles: token_exiles.into(),
            countered_graveyard_exiles,
            shuffle_spell: false,
            bottom_spell: before.zone == Zone::Stack
                && self.stack_graveyard_bottom(before.reference),
            shuffle_self: own == Some(ZoneReplacementRule::RevealShuffleSelf),
            exile_for_extra_turn: before.zone == Zone::Battlefield
                && own == Some(ZoneReplacementRule::ExileSelfForExtraTurn),
            exile_spell: own == Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard)
                || self.turn_exiles_graveyard_card(object)
                || (before.zone == Zone::Stack && self.stack_graveyard_exile(before.reference))
                || (before.zone == Zone::Battlefield
                    && own == Some(ZoneReplacementRule::ExileSelfCreatureDeath))
                || exile_from_providers
                || (creature_departure
                    && death_exile::live_damage_exile(
                        self,
                        self.state.permanent_damage_history.as_ref(),
                        before.reference,
                    )),
            exile_on_battlefield_exit,
            madness: false,
            granted_madness: false,
            reveal_discard_to_library_top: false,
            discard_to_battlefield: before.zone == Zone::Hand
                && own == Some(ZoneReplacementRule::OpponentDiscardToBattlefield)
                && discard_cause.is_some_and(|cause| cause != before.owner),
        }
    }
    pub(super) fn freeze_discard_rules(
        &self,
        before: &ObjectView,
        cause: Option<Player>,
        cycled: bool,
        providers: &[CardId],
    ) -> FrozenRules {
        let mut rules = self.freeze_zone_rules_with_cycling(
            before,
            Zone::Graveyard,
            cause,
            cycled,
            Some(providers),
        );
        rules.madness = discard_with_madness(before.card);
        rules.granted_madness = discard_with_granted_madness(self, before.id);
        rules
    }

    /// CR 616.1: ask affected players in APNAP order. Retain the original
    /// movement order for commit, including explicit library positions.
    pub(super) fn plan_zone_batch<T>(
        &mut self,
        mut frozen: Vec<(ObjectView, Zone, FrozenRules, T)>,
    ) -> Vec<(ObjectView, Plan, T)> {
        let active = self.state.active;
        let requires_apnap = frozen.len() > 1
            && frozen.iter().any(|(_, _, rules, _)| {
                // All other effects collapse to a single exile option.
                rules.dream.is_some()
                    || rules.rebound.is_some()
                    || rules.return_to_hand
                    || !rules.resolution_returns.is_empty()
                    || rules.plot
                    || rules.resolution_face.is_some()
                    || rules.prevent
                    || rules.shuffle_self
                    || rules.shuffle_spell
                    || rules.bottom_spell
                    || rules.discard_to_battlefield
                    || rules.reveal_discard_to_library_top
                    || rules.madness
                    || rules.granted_madness
                    || !rules.reflexive_exiles.is_empty()
                    || !rules.linked_graveyard_exiles.is_empty()
                    || !rules.token_exiles.is_empty()
                    || rules.exile_for_extra_turn
                    || !rules.countered_graveyard_exiles.is_empty()
            })
            && {
                let mut order = frozen
                    .iter()
                    .map(|(before, _, _, _)| affected_player(before));
                order.any(|player| player != active) && order.any(|player| player == active)
            };
        // CR 614.16. A replacement modifying the same death event can
        // create tokens. Capture eligible sources only once for this batch.
        let token_sources = std::cell::OnceCell::new();
        let plan_for = |game: &mut Self, before: &ObjectView, requested, rules| {
            let mut plan = game.plan_zone_move(before, requested, rules);
            if matches!(
                plan.completion,
                Some(ZoneMoveCompletion::ExileCreateToken(..))
            ) {
                plan.token_sources = Some(
                    token_sources
                        .get_or_init(|| game.freeze_token_sources())
                        .clone(),
                );
            }
            plan
        };
        if requires_apnap {
            let mut plans = legality_work::table(None, frozen.len());
            for player in [active, active.other()] {
                for ((before, requested, rules, _), plan) in frozen.iter_mut().zip(&mut plans) {
                    if affected_player(before) == player {
                        *plan = Some(plan_for(self, before, *requested, std::mem::take(rules)));
                    }
                }
            }
            return frozen
                .into_iter()
                .zip(plans)
                .map(|((before, _, _, data), plan)| {
                    (
                        before,
                        plan.or_rollback("every affected player was considered"),
                        data,
                    )
                })
                .collect();
        }
        frozen
            .into_iter()
            .map(|(before, requested, rules, data)| {
                let plan = plan_for(self, &before, requested, rules);
                (before, plan, data)
            })
            .collect()
    }

    pub(super) fn plan_zone_move(
        &mut self,
        before: &ObjectView,
        requested: Zone,
        mut rules: FrozenRules,
    ) -> Plan {
        if let Some(plan) = self.replay_frozen_mana_zone_plan(before.reference, requested) {
            return plan;
        }
        let meld_exiler = rules.meld_exiler;
        let cards = rules.card_components.take();
        let mut plan = self.plan_zone_move_unrecorded(before, requested, rules);
        if !plan.prevented
            && plan.destination == Zone::Graveyard
            && let Some(cards) = cards
        {
            let redirect = self.plan_zone_move_unrecorded(before, requested, *cards);
            debug_assert_eq!(redirect.destination, Zone::Exile);
            let linked = match redirect.completion {
                Some(ZoneMoveCompletion::LinkedGraveyardExile(link)) => Some(link),
                _ => None,
            };
            plan.completion = Some(ZoneMoveCompletion::ExileCardComponents(linked));
        }
        if !plan.prevented
            && plan.shuffle.is_none()
            && matches!(
                plan.destination,
                Zone::Library | Zone::Graveyard | Zone::Exile
            )
        {
            let meld = self.melded_permanent(before.reference);
            let player = if plan.card_destination() == Zone::Exile {
                meld_exiler.unwrap_or_else(|| {
                    self.state
                        .resolving
                        .as_ref()
                        .map_or(self.state.active, |resolution| resolution.item.controller)
                })
            } else {
                before.owner
            };
            if let Some(row) = self.merged_permanent(before.reference) {
                let components = row.physical_components(meld);
                if components.len() > 1
                    && !(plan.card_destination() == Zone::Library
                        && self.has_attacker_library_order(before.reference))
                {
                    plan.merge_order = Some(Box::new(
                        self.order_merged_components(MergeOrderingChoice {
                            permanent: before.reference,
                            destination: plan.card_destination(),
                            player,
                            components,
                        })
                        .into(),
                    ));
                }
            } else if let Some(meld) = meld
                && !(plan.card_destination() == Zone::Library
                    && self.has_attacker_library_order(before.reference))
            {
                plan.meld_companion_first =
                    self.order_meld_departure(before, meld, plan.destination, player);
            }
        }
        self.record_cast_mana_zone_plan(before, &plan);
        plan
    }
    fn order_meld_departure(
        &mut self,
        before: &ObjectView,
        meld: meld::MeldEntry,
        destination: Zone,
        player: Player,
    ) -> bool {
        self.order_meld_components(MeldOrderingChoice {
            permanent: before.reference,
            destination,
            player,
            components: [before.reference, meld.companion],
            front_cards: meld.front_cards,
        }) == meld.companion
    }
    pub(super) fn order_meld_components(&mut self, choice: MeldOrderingChoice) -> ObjectRef {
        if let Some(pick) = self.next_ordered_pick() {
            let Pick::MeldOrder {
                permanent,
                destination: replayed,
                first,
            } = pick
            else {
                unreachable!("exact meld ordering replay prefix");
            };
            assert_eq!(
                (permanent, replayed),
                (choice.permanent, choice.destination)
            );
            assert!(choice.components.contains(&first));
            return first;
        }
        std::panic::resume_unwind(Box::new(Request::MeldOrder(choice)));
    }
    pub(super) fn order_merged_components(
        &mut self,
        mut choice: MergeOrderingChoice,
    ) -> Vec<ObjectRef> {
        let mut ordered = Vec::with_capacity(choice.components.len());
        while choice.components.len() > 1 {
            let Some(pick) = self.next_ordered_pick() else {
                std::panic::resume_unwind(Box::new(Request::MergeOrder(choice)));
            };
            let Pick::MeldOrder {
                permanent,
                destination,
                first,
            } = pick
            else {
                unreachable!("exact component ordering replay prefix");
            };
            assert_eq!(
                (permanent, destination),
                (choice.permanent, choice.destination)
            );
            let index = choice
                .components
                .iter()
                .position(|&object| object == first)
                .or_rollback("each ordered component is still available");
            ordered.push(choice.components.remove(index));
        }
        ordered.extend(choice.components);
        ordered
    }
    pub(super) fn order_discarded_library_top(
        &mut self,
        player: Player,
        mut cards: Vec<ObjectRef>,
    ) -> Vec<ObjectRef> {
        if cards.len() < 2 {
            return cards;
        }
        let members = linear::IdSet::objects(&cards);
        let mut used = linear::IdSet::default();
        let mut ordered = Vec::with_capacity(cards.len());
        while ordered.len() + 1 < cards.len() {
            let Some(pick) = self.next_ordered_pick() else {
                cards.retain(|&object| !used.contains(linear::identity(Some(object))));
                std::panic::resume_unwind(Box::new(Request::DiscardLibraryOrder {
                    player,
                    remaining: cards.into(),
                }));
            };
            let Pick::DiscardLibraryOrder {
                player: recorded,
                object,
            } = pick
            else {
                unreachable!("exact discarded card ordering replay prefix");
            };
            let key = linear::identity(Some(object));
            assert_eq!(recorded, player, "owner of the discarded cards");
            assert!(
                members.contains(key) && used.insert(key),
                "unplaced discarded card"
            );
            ordered.push(object);
        }
        ordered.extend(
            cards
                .into_iter()
                .filter(|&object| !used.contains(linear::identity(Some(object)))),
        );
        ordered
    }

    fn plan_zone_move_unrecorded(
        &mut self,
        before: &ObjectView,
        requested: Zone,
        rules: FrozenRules,
    ) -> Plan {
        // A true prohibition stops the event before replacement selection; it
        // must never become a competing "prevent" replacement or a paid cost.
        if (requested == Zone::Exile && self.graveyard_exile_prohibited(before.id))
            || (requested == Zone::Battlefield
                && !rules.prevalidated_entry
                && self.battlefield_entry_prohibited(before.id, before.kinds, false))
        {
            return Plan {
                completion: None,
                destination: requested,
                prevented: true,
                shuffle: None,
                reflexive: None,
                meld_companion_first: false,
                merge_order: None,
                library_index: None,
                token_sources: None,
            };
        }
        #[cfg(feature = "test-support")]
        let test_replacement = match requested {
            Zone::Exile
                if TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM
                    .with(|target| target.get() == Some(before.reference)) =>
            {
                Some(ZoneReplacementKind::LibraryBottom)
            }
            Zone::Exile
                if TEST_REDIRECT_EXILE_TO_BATTLEFIELD
                    .with(|target| target.get() == Some(before.reference)) =>
            {
                Some(ZoneReplacementKind::Battlefield)
            }
            Zone::Battlefield
                if TEST_REDIRECT_ENTRY_TO_EXILE
                    .with(|target| target.get() == Some(before.reference)) =>
            {
                Some(ZoneReplacementKind::Exile)
            }
            Zone::Hand
                if TEST_EXILE_INSTEAD_OF_HAND
                    .with(|target| target.get() == Some(before.reference)) =>
            {
                Some(ZoneReplacementKind::Exile)
            }
            _ => None,
        };
        #[cfg(not(feature = "test-support"))]
        let test_replacement = None;
        let exile_uncast_entry = || {
            let include_tokens = self.uncast_creature_token_entry_exile_source().is_some();
            let entrant = &self.state.objects[before.id as usize];
            (entrant.is_card() || include_tokens && (entrant.is_token() || entrant.is_spell_copy()))
                && self.exiles_uncast_creature_entries()
                && self.uncast_entry_is_projected_creature(&entries::EntryMove::from_view(
                    before.clone(),
                    Zone::Battlefield,
                    false,
                ))
        };
        let exile_on_entry = requested == Zone::Battlefield
            && (rules.exile_on_entry || (!rules.prevalidated_entry && exile_uncast_entry()));
        let exile_on_exit = rules.exile_on_battlefield_exit
            || (before.zone == Zone::Stack
                && (self.state.objects[before.id as usize].flashback
                    || (requested != Zone::Exile
                        && self.marked_for_exile_on_exit(before.reference))));
        if !rules.prevent
            && test_replacement.is_none()
            && requested != Zone::Graveyard
            && !exile_on_exit
            && !exile_on_entry
        {
            return Plan {
                completion: None,
                destination: requested,
                prevented: false,
                shuffle: None,
                reflexive: None,
                meld_companion_first: false,
                merge_order: None,
                library_index: None,
                token_sources: None,
            };
        }
        let mut choices = Vec::new();
        if rules.dream.is_some() {
            choices.push(ZoneReplacementKind::DreamExile);
        }
        if rules.rebound.is_some() {
            choices.push(ZoneReplacementKind::Rebound);
        }
        if rules.return_to_hand {
            choices.push(ZoneReplacementKind::ReturnToHandOnResolution);
        }
        choices.extend(
            rules
                .resolution_returns
                .iter()
                .map(|&trigger| ZoneReplacementKind::ExileOnResolutionReturn { trigger }),
        );
        if rules.plot {
            choices.push(ZoneReplacementKind::Plot);
        }
        if let Some((_, face)) = rules.resolution_face {
            match face {
                CastFace::Adventure => choices.push(ZoneReplacementKind::AdventureExile),
                CastFace::Omen => choices.push(ZoneReplacementKind::OmenShuffle),
                _ => {}
            }
        }
        if rules.prevent {
            choices.push(ZoneReplacementKind::Prevent);
        }
        if let Some(effect) = test_replacement {
            choices.push(effect);
        }
        if (exile_on_entry
            || exile_on_exit
            || rules.exile_spell
            || self.death_exile_destination(before, requested) != requested)
            && !choices.contains(&ZoneReplacementKind::Exile)
        {
            choices.push(ZoneReplacementKind::Exile);
        }
        for (ability, source) in &rules.reflexive_exiles {
            choices.push(ZoneReplacementKind::ExileReflexive {
                source: source.reference,
                ability: *ability,
            });
        }
        for replacement in &rules.linked_graveyard_exiles {
            choices.push(ZoneReplacementKind::ExileLinked {
                source: replacement.source,
            });
        }
        for &(source, _, _) in &rules.token_exiles {
            choices.push(ZoneReplacementKind::ExileCreateToken { source });
        }
        if rules.exile_for_extra_turn {
            choices.push(ZoneReplacementKind::ExileForExtraTurn);
        }
        for &(source, counter, _) in &rules.countered_graveyard_exiles {
            choices.push(ZoneReplacementKind::ExileWithCounter { source, counter });
        }
        if requested == Zone::Graveyard && rules.shuffle_self {
            choices.push(ZoneReplacementKind::RevealShuffle);
        }
        if requested == Zone::Graveyard && rules.shuffle_spell {
            choices.push(ZoneReplacementKind::Shuffle);
        }
        if requested == Zone::Graveyard && rules.bottom_spell {
            choices.push(ZoneReplacementKind::LibraryBottom);
        }
        if requested == Zone::Graveyard && rules.discard_to_battlefield {
            choices.push(ZoneReplacementKind::Battlefield);
        }
        if rules.madness {
            choices.push(ZoneReplacementKind::Madness);
        }
        if rules.granted_madness {
            choices.push(ZoneReplacementKind::MadnessForPrintedMana);
        }
        if rules.reveal_discard_to_library_top {
            let optional_only = choices.is_empty();
            choices.push(ZoneReplacementKind::RevealDiscardToLibraryTop);
            if optional_only {
                choices.push(ZoneReplacementKind::DeclineDiscardToLibraryTop);
            }
        }
        let entry_exile_prohibited = exile_on_entry && self.graveyard_exile_prohibited(before.id);
        let finalize = |effect| {
            let mut plan = Self::zone_plan(effect, &rules, exile_on_exit);
            if entry_exile_prohibited && plan.destination == Zone::Exile {
                plan.prevented = true;
            }
            plan
        };
        let effect = match choices.as_slice() {
            [] => {
                return Plan {
                    completion: None,
                    destination: requested,
                    prevented: false,
                    shuffle: None,
                    reflexive: None,
                    meld_companion_first: false,
                    merge_order: None,
                    library_index: None,
                    token_sources: None,
                };
            }
            [effect] => *effect,
            _ => {
                if let Some(pick) = self.next_ordered_pick() {
                    let Pick::Zone(pick) = pick else {
                        unreachable!("exact zone replay prefix");
                    };
                    assert_eq!(
                        (pick.object, pick.requested),
                        (before.reference, requested),
                        "exact zone replay prefix"
                    );
                    assert!(
                        choices.contains(&pick.effect),
                        "live zone replacement choice"
                    );
                    return finalize(pick.effect);
                }
                let affected = affected_player(before);
                let revealed_library_card = before.zone == Zone::Library
                    && self.public_library_cast_contains(before.reference);
                let can_view_card = match before.zone {
                    Zone::Library => {
                        revealed_library_card
                            || self.visible_library_top(affected, before.owner)
                                == Some(before.reference)
                    }
                    Zone::Exile => self.can_view_hideaway(affected, before.reference),
                    _ => true,
                };
                let request = Request::Zone(ZoneRequest {
                    object: before.reference,
                    requested,
                    affected,
                    public: match before.zone {
                        Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Command => true,
                        Zone::Library => revealed_library_card,
                        Zone::Exile => !self.exiled_face_down(before.reference),
                        _ => false,
                    },
                    view: ZoneReplacementChoiceView {
                        card: can_view_card.then_some(before.card),
                        owner: before.owner,
                        from: before.zone,
                        choices,
                        prior_public_choices: Vec::new(),
                    },
                });
                // Private typed unwind uses the existing action checkpoint and never calls the panic hook.
                std::panic::resume_unwind(Box::new(request));
            }
        };
        finalize(effect)
    }
    fn zone_plan(effect: ZoneReplacementKind, rules: &FrozenRules, exile_on_exit: bool) -> Plan {
        let shuffle = match effect {
            ZoneReplacementKind::Shuffle | ZoneReplacementKind::OmenShuffle => {
                Some(ZoneShuffle::Plain)
            }
            ZoneReplacementKind::RevealShuffle => Some(ZoneShuffle::Reveal),
            _ => None,
        };
        Plan {
            completion: match effect {
                ZoneReplacementKind::ExileForExtraTurn => {
                    Some(ZoneMoveCompletion::ExileForExtraTurn)
                }
                ZoneReplacementKind::DreamExile => Some(ZoneMoveCompletion::Dream),
                ZoneReplacementKind::Rebound => Some(ZoneMoveCompletion::Rebound(
                    rules.rebound.or_rollback("marked rebound"),
                )),
                ZoneReplacementKind::ExileOnResolutionReturn { trigger } => {
                    Some(ZoneMoveCompletion::SpellResolutionReturn(trigger))
                }
                ZoneReplacementKind::Plot => Some(ZoneMoveCompletion::Plot),
                ZoneReplacementKind::Madness => Some(ZoneMoveCompletion::Madness),
                ZoneReplacementKind::MadnessForPrintedMana => {
                    Some(ZoneMoveCompletion::GrantedMadness)
                }
                ZoneReplacementKind::RevealDiscardToLibraryTop => {
                    Some(ZoneMoveCompletion::RevealDiscardToLibraryTop)
                }
                ZoneReplacementKind::AdventureExile => Some(ZoneMoveCompletion::Adventure(
                    rules.resolution_face.or_rollback("resolving adventure").0,
                )),
                ZoneReplacementKind::LibraryBottom if !exile_on_exit => {
                    Some(ZoneMoveCompletion::LibraryBottom)
                }
                ZoneReplacementKind::ExileLinked { source } => {
                    Some(ZoneMoveCompletion::LinkedGraveyardExile(
                        *rules
                            .linked_graveyard_exiles
                            .iter()
                            .find(|replacement| replacement.source == source)
                            .or_rollback("frozen linked replacement source"),
                    ))
                }
                ZoneReplacementKind::ExileCreateToken { source } => {
                    let &(_, controller, token) = rules
                        .token_exiles
                        .iter()
                        .find(|&&(provider, _, _)| provider == source)
                        .or_rollback("frozen token replacement source");
                    Some(ZoneMoveCompletion::ExileCreateToken(controller, token))
                }
                ZoneReplacementKind::ExileWithCounter { source, counter } => {
                    let (_, _, amount) = rules
                        .countered_graveyard_exiles
                        .iter()
                        .find(|&&(provider, kind, _)| provider == source && kind == counter)
                        .or_rollback("frozen countered exile replacement");
                    Some(ZoneMoveCompletion::ExileWithCounter(counter, *amount))
                }
                _ => None,
            },
            destination: match effect {
                ZoneReplacementKind::Prevent | ZoneReplacementKind::DeclineDiscardToLibraryTop => {
                    Zone::Graveyard
                }
                ZoneReplacementKind::ReturnToHandOnResolution => {
                    if exile_on_exit {
                        Zone::Exile
                    } else {
                        Zone::Hand
                    }
                }
                ZoneReplacementKind::RevealDiscardToLibraryTop => Zone::Library,
                ZoneReplacementKind::Shuffle
                | ZoneReplacementKind::RevealShuffle
                | ZoneReplacementKind::OmenShuffle
                | ZoneReplacementKind::LibraryBottom => {
                    // An exile-on-exit replacement still applies to the
                    // move within the shuffle. CR 701.24c retains the shuffle.
                    if exile_on_exit {
                        Zone::Exile
                    } else {
                        Zone::Library
                    }
                }
                ZoneReplacementKind::DreamExile
                | ZoneReplacementKind::Rebound
                | ZoneReplacementKind::ExileOnResolutionReturn { .. }
                | ZoneReplacementKind::Plot
                | ZoneReplacementKind::AdventureExile
                | ZoneReplacementKind::Exile
                | ZoneReplacementKind::Madness
                | ZoneReplacementKind::MadnessForPrintedMana
                | ZoneReplacementKind::ExileReflexive { .. }
                | ZoneReplacementKind::ExileCreateToken { .. }
                | ZoneReplacementKind::ExileLinked { .. }
                | ZoneReplacementKind::ExileForExtraTurn
                | ZoneReplacementKind::ExileWithCounter { .. } => Zone::Exile,
                ZoneReplacementKind::Battlefield => Zone::Battlefield,
                ZoneReplacementKind::DestructionShield
                | ZoneReplacementKind::DestructionHeal
                | ZoneReplacementKind::Regeneration { .. }
                | ZoneReplacementKind::SacrificeAttachment { .. } => {
                    unreachable!("destruction replacement is not a zone-move plan")
                }
            },
            prevented: effect == ZoneReplacementKind::Prevent,
            shuffle,
            meld_companion_first: false,
            merge_order: None,
            library_index: None,
            token_sources: None,
            reflexive: if let ZoneReplacementKind::ExileReflexive { source, ability } = effect {
                Some((
                    ability,
                    Box::new(
                        rules
                            .reflexive_exiles
                            .iter()
                            .find(|(index, view)| *index == ability && view.reference == source)
                            .or_rollback("frozen selected replacement source")
                            .1
                            .clone(),
                    ),
                ))
            } else {
                None
            },
        }
    }
    pub(super) fn shuffle_zone_card(&mut self, before: &ObjectView, shuffle: ZoneShuffle) {
        if shuffle == ZoneShuffle::Reveal {
            self.record_zone_reveal(before.card, before.owner, before.zone);
        }
        self.shuffle_library_cards(before.owner);
    }
    pub(super) fn suspend_zone_replacement(
        &mut self,
        request: Request,
        checkpoint: State,
        actor: Player,
        action: Action,
        revision: u64,
    ) -> Result<(), Error> {
        let Some(next_revision) = revision.checked_add(1) else {
            self.state = checkpoint;
            self.revision = revision;
            return Err(Error::CapacityExceeded(crate::capacity::CapacityExceeded {
                resource: "revision exhausted",
            }));
        };
        let replay = self.state.zone_rules.as_mut().and_then(|r| r.replay.take());
        let base = if let Some(replay) = replay {
            replay.base
        } else {
            let current = std::mem::replace(&mut self.state, checkpoint);
            let bytes = self.state_bytes();
            let state = std::mem::replace(&mut self.state, current);
            assert!(
                state
                    .zone_rules
                    .as_ref()
                    .is_none_or(|r| r.choice.is_none() && r.replay.is_none()),
                "nonrecursive zone checkpoint"
            );
            Base {
                state: Box::new(state),
                bytes,
                actor,
                action,
                picks: SharedVec::default(),
                stream_changes: Default::default(),
            }
        };
        self.state.pending = match &request {
            Request::Zone(zone) => Pending::ZoneReplacement {
                player: zone.affected,
            },
            Request::DiscardLibraryOrder { player, .. } => {
                Pending::ZoneReplacement { player: *player }
            }
            Request::GameLoss(loss) => Pending::GameLossReplacement {
                player: loss.player,
            },
            Request::LifeLoss(life) => Pending::LifeLossReplacement {
                player: life.player,
            },
            Request::LifeGain(life) => Pending::LifeGainReplacement {
                player: life.player,
            },
            Request::MeldOrder(order) => Pending::MeldOrdering {
                player: order.player,
            },
            Request::MergeOrder(order) => Pending::MergeOrdering {
                player: order.player,
            },
            Request::ManaExpiry { player, .. } => {
                Pending::ManaExpiryReplacement { player: *player }
            }
        };
        self.state.zone_rules.get_or_insert_default().choice =
            Some(Box::new(Choice { base, request }));
        self.revision = next_revision;
        Ok(())
    }
    pub(super) fn order_game_loss_replacement(
        &mut self,
        player: Player,
        sources: Vec<ObjectRef>,
        choosing_destination: bool,
    ) -> (ObjectRef, Option<bool>) {
        if let Some(pick) = self.next_ordered_pick() {
            let Pick::GameLoss {
                player: recorded,
                source,
                exile,
            } = pick
            else {
                unreachable!("exact game-loss replay prefix");
            };
            assert_eq!(recorded, player, "affected player of the loss event");
            assert_eq!(
                exile.is_some(),
                choosing_destination,
                "exact game-loss choice kind"
            );
            assert!(sources.contains(&source), "live loss replacement source");
            return (source, exile);
        }
        std::panic::resume_unwind(Box::new(Request::GameLoss(GameLossReplacementChoice {
            player,
            sources,
            choosing_destination,
        })));
    }

    pub(super) fn choose_game_loss_source(&mut self, source: ObjectRef) -> Result<(), Error> {
        self.choose_ordered_event(Selection::GameLossSource(source))
    }

    pub(super) fn choose_game_loss_destination(&mut self, exile: bool) -> Result<(), Error> {
        self.choose_ordered_event(Selection::GameLossDestination(exile))
    }

    pub(super) fn choose_mana_expiry_replacement(&mut self, output: usize) -> Result<(), Error> {
        self.choose_ordered_event(Selection::ManaExpiry(output))
    }
    pub(super) fn choose_zone_replacement(
        &mut self,
        effect: ZoneReplacementKind,
    ) -> Result<(), Error> {
        self.choose_ordered_event(Selection::Zone(effect))
    }
    pub(super) fn choose_discard_library_order(&mut self, object: ObjectRef) -> Result<(), Error> {
        self.choose_ordered_event(Selection::DiscardLibraryOrder(object))
    }
    pub(super) fn choose_life_replacement(
        &mut self,
        source: ObjectRef,
        ability: u16,
    ) -> Result<(), Error> {
        self.choose_ordered_event(Selection::Life { source, ability })
    }
    pub(super) fn choose_meld_order(&mut self, first: ObjectRef) -> Result<(), Error> {
        self.choose_ordered_event(Selection::MeldOrder { first })
    }
    fn choose_ordered_event(&mut self, selection: Selection) -> Result<(), Error> {
        let foreign_cast_choice = self.foreign_cast_choice_pending();
        let choice = self
            .state
            .zone_rules
            .as_mut()
            .ok_or(Error::InvalidState("zone rules"))?
            .choice
            .take()
            .ok_or(Error::InvalidState("pending choice"))?;
        let mut base = choice.base;
        base.picks.push(match (choice.request, selection) {
            (Request::Zone(request), Selection::Zone(effect)) => Pick::Zone(ZonePick {
                object: request.object,
                requested: request.requested,
                effect,
                player: request.affected,
                public: request.public,
            }),
            (
                Request::DiscardLibraryOrder { player, remaining },
                Selection::DiscardLibraryOrder(object),
            ) if remaining.contains(&object) => Pick::DiscardLibraryOrder { player, object },
            (Request::GameLoss(request), Selection::GameLossSource(source))
                if !request.choosing_destination =>
            {
                Pick::GameLoss {
                    player: request.player,
                    source,
                    exile: None,
                }
            }
            (Request::GameLoss(request), Selection::GameLossDestination(exile))
                if request.choosing_destination =>
            {
                Pick::GameLoss {
                    player: request.player,
                    source: request.sources[0],
                    exile: Some(exile),
                }
            }
            (Request::LifeLoss(request), Selection::Life { source, ability }) => Pick::Life {
                player: request.player,
                amount: request.amount,
                source,
                ability,
            },
            (Request::LifeGain(request), Selection::Life { source, ability }) => Pick::Life {
                player: request.player,
                amount: request.amount,
                source,
                ability,
            },
            (Request::ManaExpiry { player, mask }, Selection::ManaExpiry(output)) => {
                Pick::ManaExpiry {
                    player,
                    mask,
                    output,
                }
            }
            (Request::MeldOrder(request), Selection::MeldOrder { first }) => Pick::MeldOrder {
                permanent: request.permanent,
                destination: request.destination,
                first,
            },
            (Request::MergeOrder(request), Selection::MeldOrder { first }) => Pick::MeldOrder {
                permanent: request.permanent,
                destination: request.destination,
                first,
            },
            _ => unreachable!("choice for the active event"),
        });
        let actor = base.actor;
        let action = base.action.clone();
        let revision = self.revision;
        let mana_replay = self.state.mana_lots.as_mut().and_then(|r| r.replay.take());
        self.state = (*base.state).clone();
        if let Some(mana_replay) = mana_replay {
            self.state.mana_lots.get_or_insert_default().replay = Some(mana_replay);
        }
        self.state.zone_rules.get_or_insert_default().replay =
            Some(Box::new(Replay { base, next: 0 }));
        let result = if matches!(self.state.pending, Pending::ManaLotSpend { .. }) {
            self.apply_mana_lot_choice(actor, action, &mut |_, _| {})
        } else {
            self.apply_transaction(actor, action)
        };
        result?;
        let replay = self
            .state
            .zone_rules
            .as_mut()
            .ok_or(Error::InvalidState("zone rules"))?
            .replay
            .take()
            .ok_or(Error::InvalidState("replay"))?;
        if replay.next != replay.base.picks.len() {
            return Err(Error::InvalidState("incomplete zone replay prefix"));
        }
        self.revision = revision;
        // The saved action runs as its original actor. Retain the actual foreign
        // replacement decision only after replay bookkeeping has been consumed.
        if foreign_cast_choice {
            self.mark_foreign_cast_choice();
        }
        Ok(())
    }
}

/// A failed casting proposal cannot conceal a real irreversible library reveal.
/// The choice/replay stack and stack-to-graveyard permissions remain checkpoint-owned.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn preserve_irreversible_reveals(
    target: &mut Option<Box<ZoneState>>,
    source: Option<&ZoneState>,
) {
    if let Some(source) = source {
        if !source.reveals.is_empty() || target.is_some() {
            target.get_or_insert_default().reveals = source.reveals.clone();
        }
    } else if let Some(target) = target {
        target.reveals.clear();
    }
}

/// Preserve only the currently live replay when restoring a staged cost.
/// A checkpoint can outlive the replay that created it, or can fail while
/// that replay is still on the caller's stack.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn transfer_live_replay(
    from: &mut Option<Box<ZoneState>>,
    to: &mut Option<Box<ZoneState>>,
) {
    let live = from.as_mut().and_then(|rules| rules.replay.take());
    if live.is_some() || to.is_some() {
        to.get_or_insert_default().replay = live;
    }
}
