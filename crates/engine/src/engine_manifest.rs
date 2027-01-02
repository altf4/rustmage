//! Owned face-down identity, public causes, and private choices.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{
    DisguiseCostModifier, MorphCost, MorphSpec, StaticAbilityFragment, TurnUpCounterAmount,
};

// CR 701.40b, 701.58b. Only the mana cost can turn a manifested or
// cloaked creature face up. Keep all its hybrid assignments, excluding
// spell-only alternatives and mana paid in lieu of an additional cost.
fn printed_mana_options(card: Card) -> impl Iterator<Item = ManaCost> {
    let only_base = crate::cards::authored::rules(card).is_some_and(|rules| {
        rules.extras.mana_alternative_replaces_additional
            || rules.extras.cost_alternative_guard.is_some()
    });
    let count = if only_base {
        1
    } else {
        targeting::evoke_start(card).unwrap_or(usize::MAX)
    };
    card.cost_options().take(count)
}

#[cfg(feature = "test-support")]
thread_local! {
    static MORPH_REVEAL_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_morph_reveal_rows() -> usize {
        MORPH_REVEAL_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn face_up_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> bool {
    let mut query = None;
    let prohibits = |fragment: &StaticAbilityFragment| {
        matches!(fragment, StaticAbilityFragment::AttachedFaceUpProhibited)
    };
    if world.has_attachment_sources()
        && ability_evaluation::attached_objects(world, object).any(|id| {
            world.definition(id).static_fragments().any(prohibits)
                && query
                    .get_or_insert_with(|| {
                        characteristic_query::CharacteristicQuery::in_world(world)
                    })
                    .continuous_fragment_available(id, prohibits)
        })
    {
        return true;
    }

    let active = world.game().state.active;
    let prevents_opponent = |fragment: &StaticAbilityFragment| {
        matches!(
            fragment,
            StaticAbilityFragment::OpponentFaceUpProhibitedOnOwnTurn
        )
    };
    world.object(object.card).controller != active
        && ability_evaluation::opponent_face_up_prohibited(world, || {
            world.static_sources().iter().copied().any(|id| {
                let source = world.object(id);
                source.zone == Zone::Battlefield
                    && source.controller == active
                    && world
                        .definition(id)
                        .static_fragments()
                        .any(prevents_opponent)
                    && query
                        .get_or_insert_with(|| {
                            characteristic_query::CharacteristicQuery::in_world(world)
                        })
                        .continuous_fragment_available(id, prevents_opponent)
            })
        })
}

/// The public rule or effect that made an object face down (CR 708.6).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FaceDownCause {
    Disguise,
    Manifest,
    Cloak,
    OtherEffect,
    ArtifactCreature,
    Morph,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FaceDownCause {
    pub(super) const CAST_METHODS: [CastMethod; 2] = [CastMethod::Disguise, CastMethod::Morph];

    pub(super) fn definition(self) -> Card {
        let identity = match self {
            Self::Disguise | Self::Cloak => "@face-down/disguise",
            Self::Manifest | Self::OtherEffect | Self::Morph => "@face-down/manifest",
            Self::ArtifactCreature => "@face-down/artifact-5-5",
        };
        Card::from_name(identity).or_rollback("pinned face-down definition")
    }

    fn printed_turn_up(self) -> Option<FaceUpMethod> {
        match self {
            Self::Manifest => Some(FaceUpMethod::ManifestMana),
            Self::Cloak => Some(FaceUpMethod::CloakMana),
            _ => None,
        }
    }

    pub(super) fn for_cast(method: CastMethod) -> Option<Self> {
        match method {
            CastMethod::Disguise => Some(Self::Disguise),
            CastMethod::Morph => Some(Self::Morph),
            _ => None,
        }
    }

    pub(super) fn is_creature_spell_definition(card: Card) -> bool {
        card == Self::Disguise.definition() || card == Self::Morph.definition()
    }

    pub(super) fn can_cast(self, card: Card) -> bool {
        match self {
            Self::Disguise => card.disguise_spec().is_some(),
            Self::Morph => card.morph_cost().is_some(),
            _ => false,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FaceDownEntry {
    pub physical: Card,
    pub cause: FaceDownCause,
    pub known: bool,
    /// Original slot plus one, retained only until the hidden cloak move commits.
    pub obscured_origin: Option<std::num::NonZeroU32>,
}

/// The public exact incarnation and any underlying card the viewer may know.
/// The current controller can look; a card revealed during a face-up special
/// action remains public knowledge (CR 708.5, 701.34b).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FaceDownPermanentView {
    pub object: ObjectRef,
    pub cause: FaceDownCause,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underlying: Option<Card>,
}

/// Private look at the cards from which manifest dread selects.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManifestChoiceView {
    pub player: Player,
    pub candidates: Vec<(ObjectRef, Card)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManifestDreadEvent {
    pub player: Player,
    pub manifested: Option<ObjectRef>,
    pub graveyard_cards: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FaceUpPaymentView {
    pub object: ObjectRef,
    pub controller: Player,
    pub cost: ManaCost,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<u32>,
    #[serde(skip)]
    pub(super) x_symbols: Option<std::num::NonZeroU8>,
    #[serde(skip)]
    pub(super) method: FaceUpMethod,
}

/// The method chosen for this exact pending payment. Equal mana costs can use
/// different methods even on the same face-down creature.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum FaceUpMethod {
    ManifestMana,
    CloakMana,
    Disguise,
    Morph,
    Megamorph,
}

impl FaceUpMethod {
    fn morph(spec: MorphSpec) -> Self {
        if spec.megamorph {
            Self::Megamorph
        } else {
            Self::Morph
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FaceDownPermanent {
    pub object: ObjectRef,
    pub underlying: Card,
    pub cause: FaceDownCause,
    pub known: bool,
    /// Players who learned this exact face-down incarnation's identity.
    pub known_to: u8,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManifestChoice {
    pub player: Player,
    pub candidates: legality_work::Rows<ObjectRef>,
    pub selected: Option<ObjectRef>,
    pub result: Option<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManifestSequence {
    player: Player,
    remaining: u128,
    pub results: legality_work::Rows<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManifestSequence {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.results.as_slice())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManifestDeath {
    pub object: ObjectRef,
    pub source: SpellView,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ManifestState {
    pub permanents: legality_work::Rows<FaceDownPermanent>,
    /// Exact physical identities for spells cast face down; never exposed to opponents.
    pub spells: legality_work::Rows<FaceDownPermanent>,
    /// Copiable characteristics hidden by an in-place face-down status change.
    pub masked_copy_recipes: legality_work::Rows<(ObjectRef, CopyRecipe)>,
    /// One choice per participant, in APNAP order. Selected cards remain in
    /// their libraries until the entire round is ready to commit.
    pub choices: legality_work::Rows<ManifestChoice>,
    pub payment: Option<FaceUpPaymentView>,
    pub deaths: legality_work::Rows<ManifestDeath>,
    pub last_event: Option<ManifestDreadEvent>,
    pub last_face_up: Option<ObjectRef>,
    pub temporary_opposing_look: [bool; 2],
    /// A face-up event whose counter replacements have not finished yet.
    pub face_up_completion: Option<FaceUpCompletion>,
    /// Only exact graveyard incarnations with a printed turn-up trigger.
    pub graveyard_turn_up_sources: legality_work::Rows<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FaceUpCompletion {
    pub object: ObjectRef,
    pub player: Player,
    pub x: u32,
    pub was_creature: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManifestState {
    pub(super) fn pending_choice(&self) -> Option<&ManifestChoice> {
        self.choices.iter().find(|choice| choice.needs_selection())
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self.permanents.len() + self.spells.len()) * std::mem::size_of::<FaceDownPermanent>()
            + std::mem::size_of_val(self.masked_copy_recipes.as_slice())
            + std::mem::size_of_val(self.graveyard_turn_up_sources.as_slice())
            + self.last_event.as_ref().map_or(0, |event| {
                std::mem::size_of::<ManifestDreadEvent>()
                    + event.graveyard_cards.len() * std::mem::size_of::<ObjectRef>()
            })
            + self
                .deaths
                .iter()
                .map(|death| std::mem::size_of::<ManifestDeath>() + death.source.owned_bytes())
                .sum::<usize>()
            + self
                .choices
                .iter()
                .map(|choice| {
                    std::mem::size_of::<ManifestChoice>()
                        + std::mem::size_of_val(choice.candidates.as_slice())
                })
                .sum::<usize>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManifestChoice {
    fn needs_selection(&self) -> bool {
        self.selected.is_none() && self.candidates.len() > 1
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn face_down_knowledge_mask(&self, controller: Player) -> u8 {
        [Player::P0, Player::P1]
            .into_iter()
            .filter(|&viewer| self.shares_information(viewer, controller))
            .fold(0, |mask, viewer| mask | (1 << viewer.index()))
    }
    pub(super) fn remember_face_down_identity(&mut self, object: ObjectRef, viewer: Player) {
        let mask = self.face_down_knowledge_mask(viewer);
        self.remember_hidden_components(mask, |reference, _| reference == object);
        if let Some(state) = &mut self.state.manifest {
            for row in state.permanents.iter_mut().chain(state.spells.iter_mut()) {
                if row.object == object {
                    row.known_to |= mask;
                }
            }
        }
    }
    pub(super) fn remember_controlled_player_faces(&mut self, player: Player, viewer: Player) {
        self.remember_hidden_components(1 << viewer.index(), |_, controller| controller == player);
        let objects = &self.state.objects;
        if let Some(state) = &mut self.state.manifest {
            for row in state.permanents.iter_mut().chain(state.spells.iter_mut()) {
                if objects.get(row.object.card as usize).is_some_and(|object| {
                    object.generation == row.object.generation && object.controller == player
                }) {
                    row.known_to |= 1 << viewer.index();
                }
            }
        }
    }

    pub(super) fn face_down_combatants(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        let manifest = self.state.manifest.as_ref();
        let combatants = manifest.map(|_| linear::IdSet::cards(&self.combatants()));
        let query = std::cell::LazyCell::new(move || self.characteristic_query());
        manifest
            .into_iter()
            .flat_map(|state| state.permanents.iter())
            .filter_map(move |row| {
                let id = row.object.card;
                (combatants
                    .as_ref()
                    .is_some_and(|cards| cards.contains(u128::from(id)))
                    && self.object_ref(id) == row.object
                    && query.is_creature(id))
                .then_some(row.object)
            })
    }

    pub(super) fn remember_face_down_combatants(&mut self, viewer: Player) {
        let cohort: Vec<_> = self.face_down_combatants().collect();
        if cohort.is_empty() {
            return;
        }
        let cohort = linear::IdSet::objects(&cohort);
        let mask = self.face_down_knowledge_mask(viewer);
        let included = |object| cohort.contains(linear::identity(Some(object)));
        self.remember_hidden_components(mask, |reference, _| included(reference));
        if let Some(state) = &mut self.state.manifest {
            for row in &mut state.permanents {
                if included(row.object) {
                    row.known_to |= mask;
                }
            }
        }
    }

    /// Looking is always available while the rule applies. Record each view
    /// at the event boundary so that later loss of the rule cannot erase it.
    pub(super) fn remember_opposing_face_down_creatures(&mut self) {
        let Some(state) = &self.state.manifest else {
            return;
        };
        let hidden = |row: &FaceDownPermanent| !row.known && row.known_to != 0b11;
        if !state.permanents.iter().any(hidden) {
            return;
        }

        let look_rule = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::LookAtOpponentFaceDownCreatures
            )
        };
        let mut query = None;
        let mut viewers = [0; 2];
        for controller in [Player::P0, Player::P1] {
            if state.temporary_opposing_look[controller.index()] {
                viewers[controller.other().index()] |= self.face_down_knowledge_mask(controller);
            }
        }
        for &id in self.state.static_sources.iter() {
            let source = &self.state.objects[id as usize];
            if source.zone == Zone::Battlefield
                && source.card.static_fragments().any(look_rule)
                && query
                    .get_or_insert_with(|| self.characteristic_query())
                    .continuous_fragment_available(id, look_rule)
            {
                viewers[source.controller.other().index()] |=
                    self.face_down_knowledge_mask(source.controller);
            }
        }
        if viewers == [0; 2] {
            return;
        }

        let learned: Vec<_> = state
            .permanents
            .iter()
            .enumerate()
            .filter(|(_, row)| hidden(row))
            .filter_map(|(index, row)| {
                let id = row.object.card;
                let object = &self.state.objects[id as usize];
                let mask = viewers[object.controller.index()];
                (row.known_to & mask != mask
                    && object.zone == Zone::Battlefield
                    && self.object_ref(id) == row.object
                    && self.current_kinds(id) & 1 != 0)
                    .then_some((index, mask))
            })
            .collect();
        for (index, mask) in learned {
            self.state
                .manifest
                .as_mut()
                .or_rollback("manifest")
                .permanents[index]
                .known_to |= mask;
        }
    }
    pub(super) fn restore_public_face_down(
        &mut self,
        current: &State,
        objects: &[ObjectRef],
        obscured: &[ObjectRef],
    ) {
        let Some(state) = &mut self.state.manifest else {
            return;
        };
        let hidden = linear::IdSet::objects(obscured);
        let public = linear::IdSet::objects(objects);
        let mut learned = linear::IdIndex::default();
        let other = current
            .manifest
            .as_ref()
            .map_or(&[][..], |s| s.permanents.as_slice());
        for (idx, row) in other.iter().enumerate() {
            learned.insert(linear::identity(Some(row.object)), idx);
        }
        for row in &mut state.permanents {
            let id = linear::identity(Some(row.object));
            if hidden.contains(id) {
                row.known = false;
                row.known_to = 0;
            } else {
                row.known |= public.contains(id);
                if let Some(index) = learned.get(id) {
                    row.known_to |= other[index].known_to;
                }
            }
        }
    }
    pub(super) fn obscure_rollback_face_down(&mut self, card: CardId) {
        if let Some(rollback) = &mut self.state.cast_rollback {
            if let Some(reference) = rollback.before.manifest.as_ref().and_then(|state| {
                state
                    .permanents
                    .iter()
                    .find(|row| row.object.card == card)
                    .map(|row| row.object)
            }) && !rollback.obscured_face_down.contains(&reference)
            {
                rollback.obscured_face_down.push(reference);
            }
            rollback
                .public_face_down
                .retain(|object| object.card != card);
        }
    }
    pub(super) fn face_up_payment_fundable(&self) -> bool {
        self.choice_hint(|| {
            let Some(request) = self.face_up_payment() else {
                return false;
            };
            if !self.is_face_down(request.object)
                || !self.on_battlefield(request.object.card)
                || self.object_ref(request.object.card) != request.object
                || self.state.objects[request.object.card as usize].controller != request.controller
            {
                return false;
            }
            self.can_fund_face_up(
                FundingGoal {
                    actor: request.controller,
                    required: request.cost.colored,
                    generic: request.cost.generic,
                    reserve: None,
                    source: None,
                },
                request.object,
                request.method,
            )
        })
    }
    pub(super) fn register_target_death(&mut self, item: &SpellView, kind: StackKind) {
        let group = self.state.active_resolution().target_group;
        let Some(bound) = item
            .targets
            .iter()
            .find(|bound| bound.group == group)
            .copied()
        else {
            return;
        };
        let Some(object) = bound.object else {
            return;
        };
        if !self.same_target_object(bound) || !self.on_battlefield(object.card) {
            return;
        }
        self.state
            .manifest
            .get_or_insert_with(Default::default)
            .deaths
            .push(ManifestDeath {
                object,
                source: SpellView {
                    kind,
                    ..item.clone()
                },
            });
    }
    pub(super) fn queue_manifest_deaths(&mut self, events: &[ZoneChange]) {
        let Some(state) = &mut self.state.manifest else {
            return;
        };
        let mut triggered = Vec::new();
        state.deaths.retain(|death| {
            let Some(event) = events.iter().find(|event| {
                event.moved
                    && event.before.zone == Zone::Battlefield
                    && event.destination == Zone::Graveyard
                    && event.before.reference == death.object
            }) else {
                return true;
            };
            if !event.death_triggers_suppressed() {
                let mut packet = death.source.clone();
                if let StackKind::TriggeredAbility { ability } = packet.kind {
                    packet.event_player = Some(event.before.controller);
                    if let Some(trigger) = packet
                        .trigger_definition()
                        .triggers()
                        .get(usize::from(ability))
                    {
                        packet.capture_event_return(event, trigger.program);
                    }
                }
                triggered.push(packet);
            }
            false
        });
        for mut item in triggered {
            item.id = self.next_stack_id();
            item.targets.clear();
            item.target_type_slots = None;
            item.mode = None;
            item.cast = None;
            item.is_copy = false;
            item.related_stack = None;
            item.additional_triggers = 0;
            self.state.pending_triggers.push(item);
        }
    }
    pub(super) fn expire_manifest_deaths(&mut self) {
        if let Some(state) = &mut self.state.manifest {
            state.deaths.clear();
        }
    }
    /// Feasibility is evaluated with the public creature spell's characteristics,
    /// never with the private card's colors, types, or printed cost.
    pub(super) fn face_down_cast_fundable(
        &self,
        player: Player,
        id: CardId,
        method: CastMethod,
    ) -> bool {
        let Some(definition) = self.face_down_cast_definition(id, method) else {
            return false;
        };
        let object = &self.state.objects[id as usize];
        let origin_permitted = match object.zone {
            Zone::Hand => object.owner == player,
            Zone::Graveyard => self.has_graveyard_cast_with_definition(
                player,
                id,
                GraveyardCastKind::Cast,
                definition,
            ),
            Zone::Exile => {
                !object.is_spell_copy()
                    && self.can_cast_exiled_face(player, id, CastFace::Normal, definition)
            }
            Zone::Library => self.can_cast_library_face(player, id, definition),
            _ => false,
        };
        origin_permitted && self.face_down_spell_fundable(player, id, definition, 0)
    }

    pub(super) fn face_down_cast_definition(&self, id: CardId, method: CastMethod) -> Option<Card> {
        let cause = FaceDownCause::for_cast(method)?;
        let object = &self.state.objects[id as usize];
        let physical = object.card;
        if object.is_token()
            || !cause.can_cast(physical)
            || !(physical.is_supported()
                || cfg!(feature = "test-support")
                    && (physical == Card::from_name("Bubble Smuggler")?
                        || physical == Card::from_name("Concealed Weapon")?))
        {
            return None;
        }
        Some(cause.definition())
    }

    pub(super) fn face_down_spell_fundable(
        &self,
        player: Player,
        id: CardId,
        definition: Card,
        surcharge: u32,
    ) -> bool {
        !self.spell_origin_prohibited(player, id, definition)
            && !legality_work::rows(self.prohibited_cast_values(player)).contains(&0)
            && self.spell_creature_type_limit_allows(player, definition, GrantedSubtypes::default)
            && 3u32.checked_add(surcharge).is_some_and(|generic| {
                self.spell_can_fund_for_definition(
                    player,
                    id,
                    ManaCost {
                        colored: [0; 6],
                        generic,
                    },
                    definition,
                )
            })
    }

    /// Begin a face-down spell with only its public copiable values on the
    /// actual stack object. The identity stays in the owned private registry.
    pub(super) fn cast_face_down_item(
        &mut self,
        player: Player,
        id: CardId,
        method: CastMethod,
    ) -> SpellView {
        let cause = FaceDownCause::for_cast(method).or_rollback("face-down cast method");
        let reference = self.object_ref(id);
        let object = &self.state.objects[id as usize];
        let physical = object.card;
        let origin = object.zone;
        let known = match origin {
            Zone::Graveyard => true,
            Zone::Exile => self.can_view_hideaway(player.other(), reference),
            Zone::Library => {
                self.visible_library_top(player.other(), object.owner) == Some(reference)
            }
            _ => false,
        };
        let private_handle = match origin {
            Zone::Hand => true,
            Zone::Library => self.public_library_top(object.owner) != Some(reference),
            Zone::Exile => self.exiled_face_down(reference),
            _ => false,
        };
        if origin == Zone::Hand {
            // Conceal the choice among known candidates for the selected method.
            // A rollback restores pre-announcement knowledge.
            let objects = &self.state.objects;
            self.state.known_hand.retain(|known| {
                let card = &objects[known.card as usize];
                card.owner != player || !cause.can_cast(card.card)
            });
        }
        let item = self.cast_item_with_face_down(
            player,
            id,
            [0; 6],
            Some((cause.definition(), private_handle)),
        );
        let known_to = self.face_down_knowledge_mask(player);
        self.state
            .manifest
            .get_or_insert_with(Default::default)
            .spells
            .push(FaceDownPermanent {
                object: item.source.or_rollback("face-down cast has source").object,
                underlying: physical,
                cause,
                known,
                known_to,
            });
        item
    }

    pub(super) fn take_face_down_spell(
        &mut self,
        reference: ObjectRef,
    ) -> Option<FaceDownPermanent> {
        let state = self.state.manifest.as_mut()?;
        let index = state
            .spells
            .iter()
            .position(|row| row.object == reference)?;
        Some(state.spells.remove(index))
    }
    pub(super) fn face_up_payment(&self) -> Option<&FaceUpPaymentView> {
        self.state.manifest.as_ref()?.payment.as_ref()
    }
    pub(super) fn begin_face_up(
        &mut self,
        player: Player,
        object: ObjectRef,
        cost: ManaCost,
        x_symbols: Option<std::num::NonZeroU8>,
        morph: bool,
    ) {
        let row = *self
            .face_down_permanent_row(object)
            .or_rollback("face-up permanent");
        let method = if morph {
            let spec = self
                .face_up_printed_spec(row, Card::morph_spec)
                .or_rollback("morph cost");
            FaceUpMethod::morph(spec)
        } else if x_symbols.is_none()
            && let Some(method) = self.printed_turn_up_method(row)
            && printed_mana_options(row.underlying).any(|printed| printed == cost)
        {
            method
        } else {
            FaceUpMethod::Disguise
        };
        self.reveal_face_down_permanent(object)
            .or_rollback("face-up payment reveals the exact permanent");
        self.state.manifest.as_mut().or_rollback("manifest").payment = Some(FaceUpPaymentView {
            object,
            controller: player,
            cost,
            x: None,
            x_symbols,
            method,
        });
        self.state.pending = Pending::FaceUpPayment { player };
        self.state.passes = 0;
    }

    // A reveal alone pays the full cost. It cannot open a mana window or leave
    // either player with priority between showing the card and turning up.
    pub(super) fn turn_face_up_revealing(
        &mut self,
        player: Player,
        object: ObjectRef,
        reveal: ObjectRef,
    ) {
        self.remember_public_hand(reveal);
        self.record_zone_reveal(
            self.state.objects[reveal.card as usize].card,
            player,
            Zone::Hand,
        );
        self.state.passes = 0;
        self.turn_manifest_face_up(object, player);
    }

    pub(super) fn face_up_x_choice(&self) -> Option<XChoiceView> {
        let request = self.face_up_payment()?;
        let symbols = u32::from(request.x_symbols?.get());
        let mut minimum = 0;
        let mut maximum = (u32::MAX - request.cost.generic) / symbols;
        while minimum < maximum {
            let midpoint = minimum + (maximum - minimum).div_ceil(2);
            if self.can_fund_face_up(
                FundingGoal {
                    actor: request.controller,
                    required: request.cost.colored,
                    generic: request.cost.generic + symbols * midpoint,
                    reserve: None,
                    source: None,
                },
                request.object,
                request.method,
            ) {
                minimum = midpoint;
            } else {
                maximum = midpoint - 1;
            }
        }
        Some(XChoiceView {
            alternating: Vec::new(),
            card: request.object,
            intervals: vec![XInterval {
                minimum: 0,
                maximum,
            }],
        })
    }

    pub(super) fn choose_face_up_x(&mut self, x: u32) {
        let request = self
            .state
            .manifest
            .as_mut()
            .or_rollback("manifest")
            .payment
            .as_mut()
            .or_rollback("payment");
        let symbols = u32::from(
            request
                .x_symbols
                .take()
                .or_rollback("variable disguise")
                .get(),
        );
        request.cost.generic += symbols * x;
        request.x = Some(x);
    }
    pub(super) fn finish_face_up(&mut self, payment: Mana) {
        let request = self
            .state
            .manifest
            .as_mut()
            .or_rollback("manifest")
            .payment
            .take()
            .or_rollback("payment");
        self.spend_mana_for(
            request.controller,
            payment,
            mana_lots::Purpose::face_up(self, request.object, request.method),
        );
        // The replacement engine captures this as its resume state. Set it
        // before beginning the transition so a suspended choice is never lost.
        self.state.pending = Pending::Priority;
        self.state.priority = request.controller;
        self.state.passes = 0;
        // CR 701.58g can reveal a cloaked instant or sorcery and leave
        // it face down even after paying a copied disguise ability's cost.
        self.turn_manifest_face_up_with_x(
            request.object,
            request.controller,
            request.x.unwrap_or(0),
            request.method == FaceUpMethod::Megamorph,
        );
    }
    fn face_down_permanent_row(&self, object: ObjectRef) -> Option<&FaceDownPermanent> {
        let rows = &self.state.manifest.as_ref()?.permanents;
        ability_evaluation::face_down_row(self, rows, object, |row| row.object)
    }

    pub(super) fn face_down_physical(&self, object: ObjectRef) -> Option<Card> {
        self.face_down_permanent_row(object)
            .map(|row| row.underlying)
    }

    pub(super) fn is_face_down(&self, object: ObjectRef) -> bool {
        self.face_down_permanent_row(object).is_some()
    }

    pub(super) fn first_bound_face_down_permanent(&self, item: &SpellView) -> Option<ObjectRef> {
        item.targets
            .iter()
            .filter_map(|bound| bound.object)
            .find(|&object| {
                self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object
                    && self.is_face_down(object)
            })
    }

    pub(super) fn reveal_face_down_permanent(&mut self, object: ObjectRef) -> Option<Card> {
        let row = self
            .state
            .manifest
            .as_mut()?
            .permanents
            .iter_mut()
            .find(|row| row.object == object)?;
        row.known = true;
        let physical = row.underlying;
        self.record_zone_reveal(
            physical,
            self.state.objects[object.card as usize].owner,
            Zone::Battlefield,
        );
        Some(physical)
    }

    /// Complete a status change caused by a special action or by a resolving effect.
    /// The object keeps its battlefield incarnation.
    pub(super) fn turn_manifest_face_up(&mut self, object: ObjectRef, player: Player) -> bool {
        self.turn_manifest_face_up_with_x(object, player, 0, false)
    }

    fn turn_manifest_face_up_with_x(
        &mut self,
        object: ObjectRef,
        player: Player,
        x: u32,
        megamorph: bool,
    ) -> bool {
        if !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || face_up_prohibited(self, object)
        {
            return false;
        }
        // CR701.40g: an effect cannot turn an instant or sorcery card face up;
        // reveal it and leave the same permanent face down instead.
        let Some(physical) = self.reveal_face_down_permanent(object) else {
            return false;
        };
        if physical.kind_mask() & (4 | 8) != 0 {
            return false;
        }
        let turn = FaceUpCompletion {
            object,
            player,
            x,
            was_creature: self.is_creature(object.card),
        };
        // Evaluate the resulting copy and layer state without exposing a half
        // completed face-up transition to an affected player's choice.
        let mut prospective = self.clone();
        prospective.materialize_face_up(object);
        let card = prospective.state.objects[object.card as usize].card;
        let o = &prospective.state.objects[object.card as usize];
        let mut amount = Counters::default();
        if megamorph {
            amount.add(CounterKind::PlusOne, 1);
        }
        let counters = card.as_turned_face_up_counters();
        if !counters.is_empty() && prospective.printed_abilities_available(object.card) {
            for &(kind, value) in counters {
                let count = match value {
                    TurnUpCounterAmount::Fixed(count) => count,
                    TurnUpCounterAmount::Stat(value) => {
                        u64::try_from(prospective.stat_value(value, object, o.controller).max(0))
                            .capacity("face-up counter amount exhausted")
                    }
                };
                amount.add(kind, count);
            }
        }
        if amount.has_any() {
            let placement = replacements::CounterPlacement {
                object,
                placed_by: o.controller,
                card,
                owner: o.owner,
                controller: o.controller,
                protector: prospective.battle_protector(object),
                subtypes: prospective.granted_subtypes(object.card),
                kind: prospective.current_kinds(object.card),
                power: prospective.object_view(object.card).power,
                amount,
                effect: true,
                entry_index: None,
                phyrexian_life: 0,
                private: false,
            };
            self.state
                .manifest
                .as_mut()
                .or_rollback("manifest")
                .face_up_completion = Some(turn);
            let mode = if self.state.resolving.is_some() {
                replacements::ResumeMode::Program
            } else {
                replacements::ResumeMode::Pending
            };
            self.stage_counter_placements(vec![placement], mode);
        } else {
            self.materialize_face_up(object);
            self.queue_face_up_triggers(turn);
        }
        true
    }

    pub(super) fn turn_permanent_face_down(&mut self, object: ObjectRef) {
        if !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
            || self.is_face_down(object)
        {
            return;
        }
        let double_faced = self.merged_permanent(object).map_or_else(
            || {
                matches!(
                    self.physical_copy_faces(object),
                    copies::CopyFaces::Double { .. }
                )
            },
            mutate::MergedPermanent::has_double_faced_component,
        );
        if double_faced || self.melded_permanent(object).is_some() {
            return;
        }
        // The public top is the face we are turning down. A merged
        // permanent's battlefield slot can still hold a hidden lower face.
        let physical = self.merged_permanent(object).map_or_else(
            || self.physical_definition(object.card),
            |row| row.components[0].card,
        );
        let control_watch = self.freeze_control_watch();
        // Temporary layers already have their own expiry and restore state.
        let copied = self
            .temporary_copy_row(object)
            .map_or_else(|| self.copy_recipe(object), |row| row.original_recipe);
        let definition = FaceDownCause::OtherEffect.definition();
        self.forget_hand_size_source(object);
        self.remove_face_providers(object.card);
        self.clear_copy_recipe(object);
        // Both the turn-up cost preview and the actual turn-up must see the
        // abilities of every component, including a previously hidden one.
        let copied = self.cover_merged_components(object).or(copied);
        let body = &mut self.state.objects[object.card as usize];
        // CR 708.2 masks characteristics, not token status. Fixed tokens
        // normally get that status from the definition we are covering.
        if body.copy_kind == CopyKind::None && body.card.is_token() {
            body.copy_kind = CopyKind::Token;
        }
        body.card = definition;
        let state = self.state.manifest.get_or_insert_with(Default::default);
        state.permanents.push(FaceDownPermanent {
            object,
            underlying: physical,
            cause: FaceDownCause::OtherEffect,
            known: true,
            known_to: 0b11,
        });
        if let Some(recipe) = copied {
            state.masked_copy_recipes.push((object, recipe));
        }
        self.register_battlefield_providers(object.card);
        self.retimestamp_self_granted_statics(object);
        self.refresh_controllers_after(Some(control_watch));
        self.refresh_copy_grant_availability();
        self.refresh_combat_battle_types();
    }

    fn take_face_down_copy_recipe(&mut self, object: ObjectRef) -> Option<CopyRecipe> {
        let rows = &mut self.state.manifest.as_mut()?.masked_copy_recipes;
        let index = rows
            .iter()
            .position(|&(reference, _)| reference == object)?;
        Some(rows.remove(index).1)
    }

    /// Apply the copiable face and re-register providers without reporting the
    /// event. Counter replacement commits call this immediately before adding
    /// the finalized counters, so observers see a single completed transition.
    pub(super) fn materialize_face_up(&mut self, object: ObjectRef) {
        let control_watch = self.freeze_control_watch();
        let (physical, copied) = self
            .take_face_down_permanent(object)
            .or_rollback("face-down incarnation");
        self.forget_hand_size_source(object);
        self.remove_face_providers(object.card);
        let definition = copied.map_or(physical, |recipe| recipe.definition);
        self.state.objects[object.card as usize].card = definition;
        // The concealed copy includes both its own exceptions and any
        // mutations added under the mask. The proxy has only the latter.
        let merged = self.uncover_merged_components(object, definition);
        if let Some(recipe) = copied.or(merged) {
            self.set_copy_recipe(object, recipe);
        }
        if !self.reveal_temporary_copy(object, definition) {
            self.register_battlefield_providers(object.card);
        }
        self.retimestamp_self_granted_statics(object);
        self.refresh_controllers_after(Some(control_watch));
    }

    pub(super) fn finish_face_up_counter_replacement(&mut self) {
        let Some(turn) = self
            .state
            .manifest
            .as_mut()
            .and_then(|state| state.face_up_completion.take())
        else {
            return;
        };
        self.queue_face_up_triggers(turn);
    }

    pub(super) fn register_graveyard_turn_up_source(&mut self, id: CardId) {
        let object = self.object_ref(id);
        let state = self.state.manifest.get_or_insert_with(Default::default);
        if !state.graveyard_turn_up_sources.contains(&object) {
            state.graveyard_turn_up_sources.push(object);
        }
    }

    pub(super) fn unregister_graveyard_turn_up_source(&mut self, id: CardId) {
        if let Some(state) = &mut self.state.manifest {
            state
                .graveyard_turn_up_sources
                .retain(|object| object.card != id);
        }
    }

    fn queue_face_up_triggers(&mut self, turn: FaceUpCompletion) {
        let FaceUpCompletion {
            object,
            player,
            x,
            was_creature,
        } = turn;
        let Some(turned) = self.state.objects.get(object.card as usize) else {
            return;
        };
        if turned.zone != Zone::Battlefield || self.object_ref(object.card) != object {
            return;
        }
        let controller = turned.controller;
        let creature = self.current_kinds(object.card) & 1 != 0;
        self.state.players[player.index()]
            .turn_facts
            .face_down_entry_or_turn_up = true;
        let state = self.state.manifest.get_or_insert_with(Default::default);
        state.last_face_up = Some(object);
        let mut ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, source)| source.zone == Zone::Battlefield)
            .map(|(id, _)| id as CardId)
            .collect();
        if let Some(state) = &self.state.manifest {
            ids.extend(
                state
                    .graveyard_turn_up_sources
                    .iter()
                    .filter_map(|&source| {
                        (self.state.objects[source.card as usize].zone == Zone::Graveyard
                            && self.object_ref(source.card) == source)
                            .then_some(source.card)
                    }),
            );
        }
        for (source, grant) in self.indexed_trigger_sources(&ids) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let matched = match ability.condition.event() {
                    TriggerCondition::SelfTurnedFaceUp
                    | TriggerCondition::SelfEntersOrTurnsFaceUp => source.reference == object,
                    TriggerCondition::FilteredEntersOrTurnsFaceUpYou {
                        face_up_subtype, ..
                    } => {
                        source.controller == controller
                            && self.has_subtype(object.card, face_up_subtype)
                    }
                    TriggerCondition::SelfOrControlledCreatureTurnedFaceUp => {
                        source.reference == object || (creature && source.controller == controller)
                    }
                    TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature => {
                        creature && source.controller == controller
                    }
                    TriggerCondition::OtherControlledCreatureTurnedFaceUp => {
                        source.reference != object
                            && source.controller == controller
                            && was_creature
                            && creature
                    }
                    TriggerCondition::AnyPermanentTurnedFaceUp => true,
                    TriggerCondition::PermanentYouControlTurnedFaceUp
                    | TriggerCondition::FaceDownPermanentEntersOrTurnsUpYou => {
                        source.controller == controller
                    }
                    TriggerCondition::YouTurnPermanentFaceUp => source.controller == player,
                    _ => false,
                };
                if matched && self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                    let facts = if ability
                        .program
                        .iter()
                        .any(Instruction::uses_event_damage_actor)
                    {
                        EventObjectFacts::DamageActor(self.damage_source(object.card))
                    } else {
                        EventObjectFacts::Controller(controller)
                    };
                    let packet = self.state.pending_trigger_mut();
                    packet.event_player = Some(player);
                    if source.reference == object {
                        packet.x = Some(x);
                    }
                    packet.set_event_object(EventObjectView {
                        object,
                        facts,
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
            }
        }
    }
    pub(super) fn queue_manifest_dread_triggers(&mut self, event: ManifestDreadEvent) {
        self.state
            .manifest
            .get_or_insert_with(Default::default)
            .last_event = Some(event.clone());
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, source)| source.zone == Zone::Battlefield)
            .map(|(id, _)| id as CardId)
            .collect();
        for (source, grant) in self.indexed_trigger_sources(&ids) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::YouManifestDread
                    && source.controller == event.player
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state.pending_trigger_mut().manifest_event = Some(Box::new(event.clone()));
                }
            }
        }
    }
    pub(super) fn begin_manifest_dread(&mut self, player: Player, count: u128) {
        self.state.active_resolution_mut().manifest_sequence = (count != 0).then(|| {
            Box::new(ManifestSequence {
                player,
                remaining: count,
                results: Default::default(),
            })
        });
    }

    pub(super) fn manifest_dread_for_linked_exile_owners(&mut self, item: &SpellView) {
        let owners = self
            .linked_exile_for_item(item)
            .iter()
            .map(|object| &self.state.objects[object.card as usize])
            .filter(|object| object.is_card())
            .fold(0, |mask, object| mask | (1 << object.owner.index()));
        if owners != 0 {
            self.state.active_resolution_mut().manifest_sequence = None;
            self.start_manifest_round(
                [self.state.active, self.state.active.other()]
                    .into_iter()
                    .filter(|player| owners & (1 << player.index()) != 0),
            );
        }
    }

    pub(super) fn advance_manifest_dread(&mut self) -> bool {
        if self
            .state
            .manifest
            .as_ref()
            .is_some_and(|state| !state.choices.is_empty())
        {
            return true;
        }
        while let Some(sequence) = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.manifest_sequence.as_mut())
        {
            if sequence.remaining == 0 {
                break;
            }
            sequence.remaining -= 1;
            let player = sequence.player;
            if self.start_manifest_round([player]) {
                return true;
            }
        }
        false
    }

    /// CR 101.4 and 701.62. Each player looks privately and chooses in APNAP
    /// order. The selected cards enter together before the remaining moves.
    fn start_manifest_round(&mut self, players: impl IntoIterator<Item = Player>) -> bool {
        let choices = players
            .into_iter()
            .map(|player| {
                let candidates: Vec<_> = self.state.players[player.index()]
                    .library
                    .iter()
                    .rev()
                    .filter(|&&id| self.state.objects[id as usize].is_card())
                    .take(2)
                    .map(|&id| self.object_ref(id))
                    .collect();
                let selected = (candidates.len() == 1).then(|| candidates[0]);
                ManifestChoice {
                    player,
                    candidates: candidates.into(),
                    selected,
                    result: None,
                }
            })
            .collect();
        self.state
            .manifest
            .get_or_insert_with(Default::default)
            .choices = choices;
        self.stage_manifest_round()
    }

    pub(super) fn choose_manifest(&mut self, selected: ObjectRef) {
        let choice = self
            .state
            .manifest
            .as_mut()
            .or_rollback("manifest")
            .choices
            .iter_mut()
            .find(|choice| choice.needs_selection())
            .or_rollback("choose manifest");
        assert!(choice.candidates.contains(&selected));
        choice.selected = Some(selected);
        self.stage_manifest_round();
    }

    fn stage_manifest_round(&mut self) -> bool {
        let state = self.state.manifest.as_ref().or_rollback("manifest");
        if let Some(choice) = state.pending_choice() {
            self.state.pending = Pending::Manifest {
                player: choice.player,
            };
            return true;
        }
        // The consumed choice must not be restored as an entry continuation.
        if matches!(self.state.pending, Pending::Manifest { .. }) {
            self.state.pending = Pending::Priority;
        }
        let moves: Vec<_> = state
            .choices
            .iter()
            .filter_map(|choice| {
                let selected = choice.selected?;
                Some(
                    self.manifest_entry(selected, choice.player)
                        .or_rollback("selected manifest card remains in library"),
                )
            })
            .collect();
        if moves.is_empty() {
            self.finish_manifest_entry();
            false
        } else {
            self.stage_entries(moves, None);
            true
        }
    }

    /// Called after the staged entry commits. Cards that weren't manifested,
    /// including a card whose entry was prevented, are moved simultaneously.
    pub(super) fn finish_manifest_entry(&mut self) {
        let choices =
            std::mem::take(&mut self.state.manifest.as_mut().or_rollback("manifest").choices);
        let remaining: Vec<_> = choices
            .iter()
            .flat_map(|choice| choice.candidates.iter().copied())
            .filter(|&object| {
                self.state
                    .objects
                    .get(object.card as usize)
                    .is_some_and(|card| {
                        card.zone == Zone::Library && self.object_ref(object.card) == object
                    })
            })
            .map(|object| object.card)
            .collect();
        if let Some(sequence) = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.manifest_sequence.as_mut())
        {
            sequence
                .results
                .extend(choices.iter().filter_map(|choice| choice.result));
        }
        let events = if remaining.is_empty() {
            Vec::new()
        } else {
            let events = self.move_objects_raw(&remaining, Zone::Graveyard);
            self.finish_zone_events(&events, &[]);
            events
        };
        for choice in choices {
            let graveyard_cards = events
                .iter()
                .filter(|event| {
                    event.moved
                        && event.destination == Zone::Graveyard
                        && choice.candidates.contains(&event.before.reference)
                })
                .map(|event| event.after)
                .collect();
            // CR 701.62b: completion is an event even with no cards to move.
            self.queue_manifest_dread_triggers(ManifestDreadEvent {
                player: choice.player,
                manifested: choice.result,
                graveyard_cards,
            });
        }
    }
    pub(super) fn take_face_down_physical(&mut self, reference: ObjectRef) -> Option<Card> {
        let (physical, copied) = self.take_face_down_permanent(reference)?;
        // A departing token keeps its creation recipe in the new zone until
        // state-based actions remove it. The old view already captured its mask.
        if let Some(recipe) = copied
            && self.state.objects[reference.card as usize].is_copy_token()
        {
            self.set_copy_recipe(reference, recipe);
        }
        Some(physical)
    }

    /// A copy of a fixed token has a token definition too, but retains a
    /// creation recipe. Merged objects track their original kind separately.
    pub(super) fn is_masked_fixed_token(
        &self,
        object: ObjectRef,
        underlying: Card,
        original_recipe: Option<&CopyRecipe>,
    ) -> bool {
        underlying.is_token()
            && original_recipe.is_none()
            && self.state.objects[object.card as usize].is_copy_token()
            && self.merged_permanent(object).is_none()
    }

    fn take_face_down_permanent(
        &mut self,
        reference: ObjectRef,
    ) -> Option<(Card, Option<CopyRecipe>)> {
        let copied = self.take_face_down_copy_recipe(reference);
        if let Some(rollback) = &mut self.state.cast_rollback
            && rollback
                .before
                .manifest
                .as_ref()
                .is_some_and(|state| state.permanents.iter().any(|row| row.object == reference))
            && !rollback.obscured_face_down.contains(&reference)
            && !rollback.public_face_down.contains(&reference)
        {
            rollback.public_face_down.push(reference);
        }
        let state = self.state.manifest.as_mut()?;
        let index = state
            .permanents
            .iter()
            .position(|row| row.object == reference)?;
        let underlying = state.permanents.remove(index).underlying;
        // Restore both fields together so a departing token never transiently
        // becomes a card while destination replacements are committed.
        if self.is_masked_fixed_token(reference, underlying, copied.as_ref()) {
            let body = &mut self.state.objects[reference.card as usize];
            body.card = underlying;
            body.copy_kind = CopyKind::None;
        }
        Some((underlying, copied))
    }
    /// Build a staged, private battlefield entry using CR 708.2 copiable
    /// characteristics without exposing or mutating the library card.
    pub(super) fn manifest_entry(
        &self,
        object: ObjectRef,
        controller: Player,
    ) -> Option<entries::EntryMove> {
        let current = self.state.objects.get(object.card as usize)?;
        if current.zone != Zone::Library {
            return None;
        }
        self.face_down_entry(
            object,
            controller,
            FaceDownCause::Manifest,
            self.public_library_top(current.owner) == Some(object),
        )
    }

    pub(super) fn face_down_entry(
        &self,
        object: ObjectRef,
        controller: Player,
        cause: FaceDownCause,
        known: bool,
    ) -> Option<entries::EntryMove> {
        let current = self.state.objects.get(object.card as usize)?;
        if !matches!(
            current.zone,
            Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Exile
        ) || self.object_ref(object.card) != object
            || !current.is_card()
        {
            return None;
        }
        let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
        let view = &mut movement.before;
        view.card = cause.definition();
        view.name = "";
        view.kinds = view.card.kind_mask();
        view.colors = 0;
        view.effective_legendary = None;
        view.granted_subtypes = GrantedSubtypes::default();
        view.entry_choice = None;
        view.abilities = None;
        let Effect::Creature(power, toughness) = view.card.effect() else {
            unreachable!("face-down permanent must have creature characteristics");
        };
        view.power = i128::from(power);
        view.toughness = i128::from(toughness);
        view.power_above_base = false;
        view.keywords = view.card.keywords();
        view.face = None;
        view.copy_recipe = None;
        view.temporary_copy = None;
        view.provided_ability_origin = None;
        view.token = None;
        view.emblem = None;
        movement.controller = controller;
        movement.face_down = Some(FaceDownEntry {
            physical: current.card,
            cause,
            known,
            obscured_origin: None,
        });
        Some(movement)
    }

    pub(super) fn return_departed_permanent_face_down(
        &mut self,
        item: &SpellView,
        controller: Option<Player>,
    ) {
        let Some(event) = item.event_object.as_deref() else {
            return;
        };
        // One death, but the trigger follows each resulting card independently
        // (CR 731.3c). A departed component cannot strand the rest.
        let arrivals = if matches!(event.facts, EventObjectFacts::MergedGraveyardArrivals(_)) {
            event.graveyard_objects().collect::<Vec<_>>()
        } else {
            event.facts.departure_arrival().into_iter().collect()
        };
        let moves: Vec<_> = arrivals
            .into_iter()
            .filter_map(|object| {
                let current = &self.state.objects[object.card as usize];
                if current.zone != Zone::Graveyard
                    || current.card.kind_mask() & crate::cards::PERMANENT_KINDS == 0
                {
                    return None;
                }
                self.face_down_entry(
                    object,
                    controller.unwrap_or(current.owner),
                    FaceDownCause::OtherEffect,
                    true,
                )
            })
            .collect();
        if moves.is_empty() {
            return;
        }
        if moves.len() > 1
            && let Some(frame) = self
                .state
                .resolving
                .as_mut()
                .and_then(|r| r.search_result.as_mut())
        {
            frame.blink_companions = moves
                .iter()
                .skip(1)
                .map(|movement| (movement.before.reference, None))
                .collect();
        }
        self.stage_entries(moves, None);
    }

    pub(super) fn cloak_library_top(&mut self, player: Player, owner: Player) {
        let object = self.top_library_card(owner).map(|id| self.object_ref(id));
        let known = object.is_some() && object == self.public_library_top(owner);
        self.cloak_one(object, player, known);
    }

    pub(super) fn cloak_one(&mut self, object: Option<ObjectRef>, player: Player, known: bool) {
        if let Some(movement) = object
            .and_then(|object| self.face_down_entry(object, player, FaceDownCause::Cloak, known))
        {
            self.stage_entries(vec![movement], None);
        } else if let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.search_result.as_mut())
            && frame.capture_next_entry
        {
            frame.capture_next_entry = false;
            frame.closed = true;
        }
    }

    /// CR 702.168d checks the disguise ability on the prospective face-up
    /// permanent. Pay the creature's printed mana cost only under the
    /// independent cloak or manifest special action.
    fn printed_turn_up_method(&self, row: FaceDownPermanent) -> Option<FaceUpMethod> {
        row.cause
            .printed_turn_up()
            .filter(|_| row.underlying.is_creature() && !row.underlying.info().mana_cost.is_empty())
    }

    fn face_up_printed_spec<T>(
        &self,
        row: FaceDownPermanent,
        spec: impl Fn(Card) -> Option<T>,
    ) -> Option<T> {
        // Mirror materialize_face_up: a live temporary copy supersedes the
        // masked recipe, which in turn supersedes the physical definition.
        let copy = self
            .temporary_copy_row(row.object)
            .map(|copy| {
                let layer = copy.active();
                layer.covered.as_deref().unwrap_or(&layer.value.recipe)
            })
            .or_else(|| ability_evaluation::masked_copy_recipe(self, row.object));
        let definition = copy.map_or(row.underlying, |recipe| recipe.definition);
        let cost = spec(definition)?;
        if !definition.has_layer6_provider() {
            if !self.has_ability_removal() {
                return Some(cost);
            }
            let recipe = copy.copied().unwrap_or_else(|| CopyRecipe::new(definition));
            if let Some(available) =
                ability_evaluation::face_up_abilities_available(self, row.object, recipe)
            {
                return available.then_some(cost);
            }
        }
        let mut prospective = self.clone();
        prospective.materialize_face_up(row.object);
        ability_evaluation::during_visit(&prospective, || {
            prospective.printed_abilities_available(row.object.card)
        })
        .then_some(cost)
    }

    // Build each color's menu in hand order once per priority visit. A raw
    // proposal tests only its named hand incarnation, including its generation.
    fn visit_morph_reveals(
        &self,
        player: Player,
        object: ObjectRef,
        color: ChoiceColor,
        proposed: Option<&Action>,
        reveals: &mut Option<[legality_work::Rows<ObjectRef>; 5]>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let colors = |card: &Object| {
            #[cfg(feature = "test-support")]
            MORPH_REVEAL_ROWS.set(MORPH_REVEAL_ROWS.get().saturating_add(1));
            if card.zone == Zone::Hand && card.owner == player && card.is_card() {
                card.card.colors()
            } else {
                0
            }
        };
        if let Some(proposal) = proposed {
            return matches!(*proposal, Action::TurnFaceUpRevealing { object: target, reveal }
                if target == object && self.state.objects.get(reveal.card as usize).is_some_and(|card|
                    card.generation == reveal.generation && colors(card) & (1 << color.index()) != 0))
                && emit(proposal.clone());
        }
        let by_color = reveals.get_or_insert_with(|| {
            let mut rows: [legality_work::Rows<ObjectRef>; 5] = Default::default();
            for (id, card) in self.state.objects.iter().enumerate() {
                let mut mask = colors(card);
                while mask != 0 {
                    rows[mask.trailing_zeros() as usize].push(self.object_ref(id as CardId));
                    mask &= mask - 1;
                }
            }
            rows
        });
        by_color[color.index()]
            .iter()
            .copied()
            .any(|reveal| emit(Action::TurnFaceUpRevealing { object, reveal }))
    }

    pub(super) fn visit_face_up_actions(
        &self,
        player: Player,
        object: ObjectRef,
        proposed: Option<&Action>,
        reveals: &mut Option<[legality_work::Rows<ObjectRef>; 5]>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if self.state.pending != Pending::Priority || self.semantic_actor() != Some(player) {
            return false;
        }
        let Some(row) = self.face_down_permanent_row(object) else {
            return false;
        };
        let Some(permanent) = self.state.objects.get(object.card as usize) else {
            return false;
        };
        if permanent.zone != Zone::Battlefield
            || self.object_ref(object.card) != object
            || permanent.controller != player
            || face_up_prohibited(self, object)
            || !(row.underlying.is_supported()
                || cfg!(feature = "test-support")
                    && (row.underlying
                        == match Card::from_name("Bubble Smuggler") {
                            Some(value) => value,
                            None => return false,
                        }
                        || row.underlying
                            == match Card::from_name("Concealed Weapon") {
                                Some(value) => value,
                                None => return false,
                            }))
        {
            return false;
        }
        let printed_method = self.printed_turn_up_method(*row);
        let printed = || printed_mana_options(row.underlying).filter(|_| printed_method.is_some());
        let fundable = |cost: ManaCost, method: FaceUpMethod| {
            self.can_fund_face_up(
                FundingGoal {
                    actor: player,
                    required: cost.colored,
                    generic: cost.generic,
                    reserve: None,
                    source: None,
                },
                object,
                method,
            )
        };
        if printed_method.is_some_and(|method| {
            printed()
                .any(|cost| fundable(cost, method) && emit(Action::BeginFaceUp { object, cost }))
        }) {
            return true;
        }
        if let Some(cost) = self.face_up_printed_spec(*row, Card::morph_cost) {
            let stop = match cost {
                MorphCost::Mana(spec) => {
                    fundable(spec.mana, FaceUpMethod::morph(spec))
                        && emit(Action::BeginMorphFaceUp {
                            object,
                            cost: spec.mana,
                        })
                }
                MorphCost::Reveal(color) => {
                    let color = self.text_at(object).color(color);
                    self.visit_morph_reveals(player, object, color, proposed, reveals, emit)
                }
            };
            if stop {
                return true;
            }
        }
        let Some(spec) = self.face_up_printed_spec(*row, Card::disguise_spec) else {
            return false;
        };
        let reduction = match spec.modifier {
            DisguiseCostModifier::GenericReduction(stat) => {
                u32::try_from(self.stat_value(stat, object, player).max(0)).unwrap_or(u32::MAX)
            }
            _ => 0,
        };
        std::iter::once(spec.mana)
            .chain(spec.alternatives.iter().copied())
            .map(|base| ManaCost {
                generic: base.generic.saturating_sub(reduction),
                ..base
            })
            .any(|cost| match spec.modifier {
                DisguiseCostModifier::X(x_symbols) => {
                    fundable(cost, FaceUpMethod::Disguise)
                        && emit(Action::BeginFaceUpX {
                            object,
                            cost,
                            x_symbols,
                        })
                }
                _ => {
                    !printed().any(|printed_cost| cost == printed_cost)
                        && fundable(cost, FaceUpMethod::Disguise)
                        && emit(Action::BeginFaceUp { object, cost })
                }
            })
    }
    pub(super) fn manifest_choice_view(&self, viewer: Player) -> Option<ManifestChoiceView> {
        let state = self.state.manifest.as_ref()?;
        let visible = |choice: &&ManifestChoice| self.shares_information(viewer, choice.player);
        let choice = state
            .pending_choice()
            .filter(visible)
            .or_else(|| state.choices.iter().find(visible))?;
        let candidates = choice
            .candidates
            .iter()
            .filter_map(|&reference| {
                let object = self.state.objects.get(reference.card as usize)?;
                (object.zone == Zone::Library && self.object_ref(reference.card) == reference)
                    .then_some((reference, object.card))
            })
            .collect();
        Some(ManifestChoiceView {
            player: choice.player,
            candidates,
        })
    }
    pub(super) fn face_down_spell_views(&self, viewer: Player) -> Vec<FaceDownPermanentView> {
        self.state.manifest.as_ref().map_or_else(Vec::new, |state| {
            state
                .spells
                .iter()
                .filter_map(|row| {
                    let object = self.state.objects.get(row.object.card as usize)?;
                    (object.zone == Zone::Stack && self.object_ref(row.object.card) == row.object)
                        .then(|| FaceDownPermanentView {
                            object: row.object,
                            cause: row.cause,
                            underlying: (self.state.outcome.is_some()
                                || row.known
                                || row.known_to & (1 << viewer.index()) != 0
                                || self.shares_information(viewer, object.controller))
                            .then_some(row.underlying),
                        })
                })
                .collect()
        })
    }
    pub(super) fn face_down_views(&self, viewer: Player) -> Vec<FaceDownPermanentView> {
        self.state.manifest.as_ref().map_or_else(Vec::new, |state| {
            state
                .permanents
                .iter()
                .filter_map(|row| {
                    let object = self.state.objects.get(row.object.card as usize)?;
                    if object.zone != Zone::Battlefield
                        || self.object_ref(row.object.card) != row.object
                    {
                        return None;
                    }
                    Some(FaceDownPermanentView {
                        object: row.object,
                        cause: row.cause,
                        underlying: (self.state.outcome.is_some()
                            || row.known
                            || row.known_to & (1 << viewer.index()) != 0
                            || self.shares_information(viewer, object.controller))
                        .then_some(row.underlying),
                    })
                })
                .collect()
        })
    }
}
