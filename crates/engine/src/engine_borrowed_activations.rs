//! Activated abilities acquired from exact donor incarnations.
use super::ability_world::CharacteristicWorld;
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !*value
}
/// Acquisition identifiers are separate from public ability slots. Both are
/// allocated monotonically within an exact source incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) const DONOR_SLOT_WIDTH: u64 = 1;
// The layer evaluator and exile/graveyard inventory provision slots independently.
// Reserve separate ranges below the exact JSON integer limit. Fresh inherited
// link cohorts share the inherited range with slots so the two cannot alias.
const INHERITED_SLOT_BASE: u64 = 1 << 52;
const CHOSEN_LINK_COHORT_BASE: u64 = 1 << 51;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct LinkCohort {
    id: u64,
    paired: bool,
    live: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct SlotRow {
    pub(super) source: ObjectRef,
    grantor: Option<ObjectRef>,
    acquisition: u64,
    graveyard: bool,
    pub(super) definition: Option<Card>,
    ability: u16,
    pub(super) slot: u64,
    pub(super) inherited: Option<inherited_activations::Acquisition>,
    link: Option<LinkCohort>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type SlotRows = Option<SharedVec<SlotRow>>;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Link {
    pub source: ObjectRef,
    pub origin: Option<u64>,
    pub exiled: ObjectRef,
    pub first_slot: u64,
    pub width: u64,
    pub once_per_turn: bool,
    /// This link supplies a continuous grant to other eligible recipients.
    pub shared: bool,
    /// Materials remain associated with the crafted permanent through copy changes.
    pub craft: bool,
    /// The sole selected donor for this source ability origin, with a shared link cohort.
    pub chosen_cohort: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BorrowedAbilityView {
    pub source: ObjectRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grantor: Option<ObjectRef>,
    pub exiled: ObjectRef,
    pub definition: Card,
    /// The final five indices identify the exiled object's intrinsic mana abilities.
    pub ability: u16,
    pub slot: u64,
    pub used: bool,
    /// The acquisition limits this ability to once per turn independently of
    /// any restriction printed on the donor.
    #[serde(skip_serializing_if = "is_false")]
    pub acquired_once_per_turn: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AcquiredTriggersView {
    pub exiled: ObjectRef,
    pub definition: Card,
    pub cohort: u64,
}

// Each local link belongs to one exact incarnation. Shared grants can also
// apply to unrelated recipients. Preserve the original order across both.
#[derive(Default)]
struct SourceLinks {
    local: Vec<usize>,
    chosen: linear::IdIndex,
}
#[derive(Default)]
pub(super) struct LinkIndex {
    sources: linear::IdMap<SourceLinks>,
    shared: Vec<usize>,
    has_live_shared: bool,
}

fn origin_key(origin: Option<u64>) -> u128 {
    origin.map_or(0, |value| u128::from(value) + 1)
}

fn live_shared(game: &Game, link: &Link) -> bool {
    link.shared
        && game
            .state
            .objects
            .get(link.exiled.card as usize)
            .is_some_and(|object| {
                object.zone == Zone::Exile && object.generation == link.exiled.generation
            })
}

impl LinkIndex {
    pub(super) fn new(game: &Game, links: &legality_work::Rows<Link>) -> Self {
        let mut index = Self::default();
        for (position, link) in links.iter().enumerate() {
            if link.shared {
                index.shared.push(position);
                index.has_live_shared |= live_shared(game, link);
            }
            if !link.shared || link.chosen_cohort.is_some() {
                let source = index.sources.entry(linear::identity(Some(link.source)));
                if !link.shared {
                    source.local.push(position);
                }
                if link.chosen_cohort.is_some() {
                    source.chosen.insert(origin_key(link.origin), position);
                }
            }
        }
        index
    }

    fn source(&self, object: ObjectRef) -> Option<&SourceLinks> {
        self.sources.get(linear::identity(Some(object)))
    }

    fn positions(
        &self,
        recipient: ObjectRef,
        include_shared: bool,
    ) -> impl Iterator<Item = usize> + '_ {
        let mut local = self
            .source(recipient)
            .map_or(&[][..], |source| source.local.as_slice());
        let mut shared = if include_shared {
            self.shared.as_slice()
        } else {
            &[]
        };
        std::iter::from_fn(move || {
            let next = match (local.first(), shared.first()) {
                (None, None) => return None,
                (Some(i), Some(j)) if i < j => &mut local,
                (Some(_), None) => &mut local,
                _ => &mut shared,
            };
            let (&position, tail) = next.split_first()?;
            *next = tail;
            Some(position)
        })
    }
}

fn relevant_links<'a>(
    index: Option<&'a LinkIndex>,
    links: Option<&'a legality_work::Rows<Link>>,
    recipient: ObjectRef,
    include_shared: bool,
) -> impl Iterator<Item = &'a Link> {
    links.into_iter().flat_map(move |rows| {
        let all = index
            .is_none()
            .then(|| rows.iter())
            .into_iter()
            .flatten()
            .filter(move |link| include_shared || !link.shared);
        let selected = index
            .into_iter()
            .flat_map(move |index| index.positions(recipient, include_shared))
            .map(move |i| &rows[i]);
        all.chain(selected)
    })
}

/// Shared donor capabilities belong to their exact provider, irrespective of
/// how many currently qualified creatures receive that provider's abilities.
#[derive(Default)]
pub(super) struct SharedBorrowedCapabilities {
    pub nonmana: bool,
    fixed_types: Mana,
    variable_mana: legality_work::Rows<ManaProduction>,
}

impl SharedBorrowedCapabilities {
    /// Recipes for reflected mana types. Fixed outputs are coalesced to a
    /// single presence mask; their amounts are not payment witnesses.
    pub(super) fn mana_recipes(&self) -> impl Iterator<Item = ManaProduction> + '_ {
        (self.fixed_types != [0; 6])
            .then_some(ManaProduction::Fixed(self.fixed_types))
            .into_iter()
            .chain(self.variable_mana.iter().copied())
    }
}

pub(super) fn shared_capabilities<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> linear::IdMap<SharedBorrowedCapabilities> {
    let mut result = linear::IdMap::<SharedBorrowedCapabilities>::default();
    let mut printed = linear::IdMap::<linear::IdSet>::default();
    let links = world.game().state.borrowed_links.as_deref();
    for link in links.into_iter().flatten().filter(|link| link.shared) {
        let provider = world.object(link.source.card);
        let donor = world.object(link.exiled.card);
        if provider.zone != Zone::Battlefield
            || world.reference(link.source.card) != link.source
            || world.ability_origin(link.source.card) != link.origin
            || donor.zone != Zone::Exile
            || world.reference(link.exiled.card) != link.exiled
            || !donor.is_card()
            || !donor.card.is_creature()
        {
            continue;
        }
        let provider = linear::identity(Some(link.source));
        let capabilities = result.entry(provider);
        let card = donor.card;
        if printed.entry(provider).insert(card.index() as u128) {
            for (index, ability) in legality_work::rows(card.activations()).iter().enumerate() {
                let index = index as u16;
                if card.activation_is_template(index) {
                    continue;
                }
                match ability.mana_production().map(ManaProduction::base) {
                    None => capabilities.nonmana = true,
                    Some(ManaProduction::Fixed(mana)) => {
                        for (found, amount) in capabilities.fixed_types.iter_mut().zip(mana) {
                            *found |= u32::from(amount != 0);
                        }
                    }
                    Some(recipe) => capabilities.variable_mana.push(recipe),
                }
            }
            if !card.is_land()
                && let Some(color) = card.mana_color()
            {
                capabilities.fixed_types[color] = 1;
            }
        }
        if world.kinds(link.exiled.card) & 2 != 0 {
            let subtypes = world.subtypes(link.exiled.card);
            for (color, subtype) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .iter()
                .enumerate()
            {
                if subtypes.has(card, subtype) {
                    capabilities.fixed_types[color] = 1;
                }
            }
        }
    }
    result
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn chosen_trigger_donor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<AcquiredTriggersView> {
    let links = world.game().state.borrowed_links.as_ref()?;
    let object = world.object(id);
    if object.zone != Zone::Battlefield || !object.card.grants_chosen_linked_creature_abilities() {
        return None;
    }
    let source = world.reference(id);
    let origin = world.ability_origin(id);
    let link = if let Some(index) = ability_evaluation::link_index(world) {
        &links[index.source(source)?.chosen.get(origin_key(origin))?]
    } else {
        links.iter().find(|link| {
            link.chosen_cohort.is_some() && link.source == source && link.origin == origin
        })?
    };
    let donor = world.object(link.exiled.card);
    (donor.zone == Zone::Exile
        && world.reference(link.exiled.card) == link.exiled
        && !world.game().exiled_face_down(link.exiled))
    .then(|| AcquiredTriggersView {
        exiled: link.exiled,
        definition: donor.card,
        cohort: link.chosen_cohort.or_rollback("chosen linked donor"),
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Use {
    pub source: ObjectRef,
    pub slot: u64,
    pub turn: u32,
    pub lifetime: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GraveyardBorrowedAbilityView {
    pub source: ObjectRef,
    pub graveyard: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    pub slot: u64,
    pub used: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Descriptor {
    // Evaluated with the donor's layer-three text. This does not participate in
    // slot identity, so changing a word never resets a once-per-turn limit.
    pub words: TextChanges,
    pub source: ObjectRef,
    pub grantor: Option<ObjectRef>,
    pub donor: ObjectRef,
    pub zone: Zone,
    pub definition: Card,
    pub ability: u16,
    pub slot: u64,
    pub(super) link: Option<LinkCohort>,
    pub used: bool,
    pub once_per_turn: bool,
    pub(super) acquisition: u64,
    pub(super) inherited: Option<inherited_activations::Acquisition>,
    pub(super) mana: Option<ManaProduction>,
    pub(super) attachment: Option<AttachmentTriggerView>,
}
// Copies of the same intrinsic land tap on one graveyard borrower
// have one cost and output. Only the emitted donor identity differs.
// Printed activations and per-acquisition restrictions stay separate.
#[derive(Default)]
enum IntrinsicTap {
    #[default]
    Unchecked,
    Unavailable,
    Available(Mana),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Descriptor {
    fn requested(&self, action: &Action) -> bool {
        match action {
            Action::AnnounceGraveyardBorrowedMana {
                graveyard, ability, ..
            }
            | Action::AnnounceGraveyardBorrowedAbility {
                graveyard, ability, ..
            } => {
                self.zone == Zone::Graveyard && self.donor == *graveyard && self.ability == *ability
            }
            Action::AnnounceBorrowedMana {
                exiled, ability, ..
            }
            | Action::AnnounceBorrowedAbility {
                exiled, ability, ..
            } => self.zone == Zone::Exile && self.donor == *exiled && self.ability == *ability,
            Action::AnnounceInheritedMana { source, slot, .. }
            | Action::AnnounceInheritedAbility { source, slot, .. } => {
                self.inherited.is_some() && self.source == *source && self.slot == *slot
            }
            _ => false,
        }
    }

    fn graveyard_tap_key(self) -> Option<u128> {
        use crate::cards::activation_slots::{INTRINSIC_COLORLESS, INTRINSIC_FALLBACK};
        (self.zone == Zone::Graveyard
            && (INTRINSIC_COLORLESS..INTRINSIC_FALLBACK).contains(&self.ability)
            && self.mana.is_none()
            && self.attachment.is_none()
            && self.link.is_none()
            && !self.once_per_turn
            && !self.rules().has_use_limit())
        .then_some(((self.definition.index() as u128) << 16) | u128::from(self.ability))
    }

    pub(super) fn link_cohort(self) -> u64 {
        self.link.map_or(self.slot, |link| link.id)
    }

    pub(super) fn rules(self) -> &'static ActivatedAbility {
        self.definition.activation(self.ability)
    }

    pub(super) fn mana_production(self) -> Option<ManaProduction> {
        self.mana.or_else(|| self.rules().mana_production())
    }

    pub(super) fn mana_action(
        self,
        counters: Counters,
        payment: Option<Mana>,
        production: Mana,
    ) -> Action {
        let card = self.source.card;
        let ability = self.ability;
        match (self.zone, payment) {
            (Zone::Battlefield, None) => Action::AnnounceInheritedMana {
                source: self.source,
                slot: self.slot,
                counter_payment: counters,
                production,
            },
            (Zone::Battlefield, Some(payment)) => Action::ActivateInheritedMana {
                source: self.source,
                slot: self.slot,
                counter_payment: counters,
                payment,
                production,
            },
            (Zone::Graveyard, None) => Action::AnnounceGraveyardBorrowedMana {
                card,
                graveyard: self.donor,
                ability,
                counter_payment: counters,
                production,
            },
            (Zone::Graveyard, Some(payment)) => Action::ActivateGraveyardBorrowedMana {
                card,
                graveyard: self.donor,
                ability,
                counter_payment: counters,
                payment,
                production,
            },
            (_, None) => Action::AnnounceBorrowedMana {
                card,
                exiled: self.donor,
                ability,
                counter_payment: counters,
                production,
            },
            (_, Some(payment)) => Action::ActivateBorrowedMana {
                card,
                exiled: self.donor,
                ability,
                counter_payment: counters,
                payment,
                production,
            },
        }
    }

    fn slot_row(self) -> SlotRow {
        let intrinsic = self.ability >= crate::cards::activation_slots::INTRINSIC_COLORLESS
            && self.ability < crate::cards::activation_slots::INTRINSIC_FALLBACK;
        SlotRow {
            source: self.source,
            grantor: self.grantor,
            acquisition: self.acquisition,
            graveyard: self.zone == Zone::Graveyard,
            definition: (!intrinsic).then_some(self.definition),
            ability: self.ability,
            slot: self.slot,
            inherited: self.inherited,
            link: self.inherited.and(self.link),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn abilities<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> Vec<Descriptor> {
    let mut result = inventory(world, id, InventoryStage::Live);
    result.extend(inherited_activations::abilities(world, id));
    result
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_shared_links<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    let game = world.game();
    let Some(links) = game.state.borrowed_links.as_ref() else {
        return false;
    };
    if let Some(index) = ability_evaluation::link_index(world) {
        return index.has_live_shared;
    }
    links.iter().any(|link| live_shared(game, link))
}

pub(super) fn shared_any_player_activation_counters(
    game: &Game,
    controller: Player,
) -> Vec<CounterKind> {
    use crate::cards::StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter;

    let mut kinds = Vec::new();
    let mut seen = [false; CounterKind::ALL.len()];
    let mut providers = linear::IdSet::default();
    let query = std::cell::LazyCell::new(|| game.characteristic_query());
    for link in game.state.borrowed_links.as_deref().into_iter().flatten() {
        if !live_shared(game, link) {
            continue;
        }
        let donor = &game.state.objects[link.exiled.card as usize];
        if !donor.is_card()
            || !donor.card.is_creature()
            || !donor
                .card
                .activations()
                .iter()
                .any(|ability| ability.origin == ActivationOrigin::BattlefieldAnyPlayer)
            || !game.on_battlefield(link.source.card)
            || game.object_ref(link.source.card) != link.source
            || game.copy_ability_origin(link.source) != link.origin
        {
            continue;
        }
        let provider = &game.state.objects[link.source.card as usize];
        if provider.controller != controller
            || !providers.insert(linear::identity(Some(link.source)))
        {
            continue;
        }
        for (index, group) in provider.card.static_ability_groups().iter().enumerate() {
            for fragment in group.fragments {
                if let GrantLinkedExileCreatureActivationsWithCounter(kind) = *fragment
                    && !seen[kind as usize]
                    && query.continuous_group_available(link.source, index, group)
                {
                    seen[kind as usize] = true;
                    kinds.push(kind);
                }
            }
        }
    }
    kinds
}

fn source_ids<W: CharacteristicWorld + ?Sized>(world: &W, include_graveyard: bool) -> Vec<CardId> {
    if has_shared_links(world) {
        return (0..world.game().state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| world.object(id).zone == Zone::Battlefield)
            .collect();
    }
    let mut sources = if include_graveyard {
        world.static_sources().to_vec()
    } else {
        Vec::new()
    };
    let mut seen = linear::card_ids(&sources);
    for link in world
        .game()
        .state
        .borrowed_links
        .as_ref()
        .into_iter()
        .flat_map(|rows| rows.iter())
    {
        if seen.insert(link.source.card) {
            sources.push(link.source.card);
        }
    }
    sources
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum InventoryStage {
    Live,
    Registry,
    BeforeLayerSix,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn inventory<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    stage: InventoryStage,
) -> Vec<Descriptor> {
    let index = ability_evaluation::link_index(world);
    inventory_with_shared(world, id, stage, index.as_deref(), true)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn local_abilities<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Vec<Descriptor> {
    let index = ability_evaluation::link_index(world);
    inventory_with_shared(world, id, InventoryStage::Live, index.as_deref(), false)
}

fn inventory_with_shared<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    stage: InventoryStage,
    index: Option<&LinkIndex>,
    include_shared: bool,
) -> Vec<Descriptor> {
    let source = world.object(id);
    if source.zone != Zone::Battlefield
        || !source.card.borrows_activations() && !(include_shared && has_shared_links(world))
    {
        return Vec::new();
    }
    let recipient = world.reference(id);
    let check_available = stage == InventoryStage::Live;
    let mut result = Vec::new();
    let mut query = None;
    for link in relevant_links(
        index,
        world.game().state.borrowed_links.as_deref(),
        recipient,
        include_shared,
    ) {
        let mut mana_only = false;
        let grantor = if link.shared {
            let provider = world.object(link.source.card);
            if provider.zone != Zone::Battlefield
                || provider.controller != source.controller
                || world.reference(link.source.card) != link.source
                || world.ability_origin(link.source.card) != link.origin
            {
                continue;
            }
            let fragment = |f: &crate::cards::StaticAbilityFragment| {
                matches!(f, crate::cards::StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter(kind)
                    if world.counter_count(id, *kind) != 0)
            };
            if !provider.card.static_fragments().any(fragment) || world.kinds(id) & 1 == 0 {
                continue;
            }
            if check_available {
                let Some(only) = query
                    .get_or_insert_with(|| {
                        characteristic_query::CharacteristicQuery::in_world(world)
                    })
                    .linked_exile_activation_grant_mana_only(id, link.source, fragment)
                else {
                    continue;
                };
                mana_only = only;
            }
            Some(link.source)
        } else {
            if !source.card.borrows_exiled_activations()
                || link.source != recipient
                || !link.craft && link.origin != world.ability_origin(id)
                || check_available && !world.printed_abilities_available(id)
            {
                continue;
            }
            None
        };
        let card = world.object(link.exiled.card);
        if card.zone != Zone::Exile
            || world.reference(link.exiled.card) != link.exiled
            || link.shared && (!card.is_card() || !card.card.is_creature())
        {
            continue;
        }
        let chosen_link = link.chosen_cohort.map(|id| LinkCohort {
            id,
            paired: true,
            live: true,
        });
        if chosen_link.is_some()
            && (!source.card.grants_chosen_linked_creature_abilities()
                || !card.is_card()
                || world.game().exiled_face_down(link.exiled))
        {
            continue;
        }
        // A permanent may acquire a zone-restricted ability. Its source zone is
        // checked when enumerating activations, independently of possessing it.
        for index in 0..card.card.activations().len() {
            if card.card.activation_is_template(index as u16)
                || mana_only
                    && card
                        .card
                        .activation(index as u16)
                        .mana_production()
                        .is_none()
            {
                continue;
            }
            let slot = 0;
            result.push(Descriptor {
                words: TextChanges::default(),
                source: recipient,
                grantor,
                donor: link.exiled,
                zone: Zone::Exile,
                definition: card.card,
                ability: index as u16,
                slot,
                link: chosen_link,
                used: false,
                once_per_turn: link.once_per_turn,
                acquisition: link.first_slot,
                inherited: None,
                mana: None,
                attachment: None,
            });
        }
        if world.kinds(link.exiled.card) & 2 != 0 {
            let subtypes = world.subtypes(link.exiled.card);
            for (color, subtype) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .iter()
                .enumerate()
            {
                if !subtypes.has(card.card, subtype) {
                    continue;
                }
                let slot = 0;
                result.push(Descriptor {
                    words: TextChanges::default(),
                    source: recipient,
                    grantor,
                    donor: link.exiled,
                    zone: Zone::Exile,
                    definition: card.card,
                    ability: crate::cards::activation_slots::intrinsic(color),
                    slot,
                    link: chosen_link,
                    used: false,
                    once_per_turn: link.once_per_turn,
                    acquisition: link.first_slot,
                    inherited: None,
                    mana: None,
                    attachment: None,
                });
            }
        }
        if !card.card.is_land() && card.card.mana_color().is_some() {
            let slot = 0;
            result.push(Descriptor {
                words: TextChanges::default(),
                source: recipient,
                grantor,
                donor: link.exiled,
                zone: Zone::Exile,
                definition: card.card,
                ability: u16::MAX,
                slot,
                link: chosen_link,
                used: false,
                once_per_turn: link.once_per_turn,
                acquisition: link.first_slot,
                inherited: None,
                mana: None,
                attachment: None,
            });
        }
    }
    if let Some(scope) = source.card.graveyard_activation_scope() {
        if stage == InventoryStage::BeforeLayerSix {
            result.extend(graveyard_borrowing::inventory_for_scope(world, id, scope));
        } else {
            result.extend(graveyard_borrowing::inventory(world, id));
        }
    }
    assign_slots(world, &mut result);
    result
}

// Non-inherited abilities are assigned in one batch per exact recipient.
// Group by grantor, then acquisition, donor zone, definition and ability.
// The key contains a 64-bit acquisition, one zone bit, an optional u16
// catalogue ID and (for an individual slot) a 16-bit ability index.
#[derive(Default)]
struct GrantSlots {
    identities: linear::IdMap<Option<u64>>,
    paired: linear::IdMap<Option<u64>>,
}

impl GrantSlots {
    fn cohort(row: SlotRow) -> u128 {
        debug_assert!(row.inherited.is_none());
        let definition = row.definition.map_or(0, |card| card.index() as u128 + 1);
        (u128::from(row.acquisition) << 18) | (u128::from(row.graveyard) << 17) | definition
    }

    fn slot(&mut self, row: SlotRow) -> &mut Option<u64> {
        self.identities
            .entry((Self::cohort(row) << 16) | u128::from(row.ability))
    }

    fn pair(&mut self, row: SlotRow) -> Option<LinkCohort> {
        if !paired_ghost_activation(row.definition?, row.ability) {
            return None;
        }
        let first = self.paired.entry(Self::cohort(row));
        let id = (*first).map_or(row.slot, |old| old.min(row.slot));
        *first = Some(id);
        Some(LinkCohort {
            id,
            paired: true,
            live: true,
        })
    }
}

fn was_used(uses: &ability_evaluation::Uses, ability: &Descriptor) -> bool {
    uses.get(linear::identity(Some(ability.source)))
        .is_some_and(|slots| slots.contains(ability.slot))
}

// Existing slot identities stay stable. New candidates receive provisional
// slots in inventory order, the same order used when persisting the registry.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn assign_slots<W: CharacteristicWorld + ?Sized>(world: &W, abilities: &mut [Descriptor]) {
    let Some(first) = abilities.first() else {
        return;
    };
    let rows = ability_evaluation::source_slots(world, first.source);
    let mut next = 0;
    let mut grants = linear::IdMap::<GrantSlots>::default();
    for row in rows {
        if row.inherited.is_some() {
            continue;
        }
        let grant = grants.entry(linear::identity(row.grantor));
        grant.slot(row).get_or_insert(row.slot);
        grant.pair(row);
        next = next.max(row.slot.saturating_add(1));
    }
    let uses = ability_evaluation::borrowed_uses(world);
    for ability in abilities {
        let row = ability.slot_row();
        let grant = grants.entry(linear::identity(row.grantor));
        ability.slot = *grant.slot(row).get_or_insert_with(|| {
            let slot = (next < CHOSEN_LINK_COHORT_BASE)
                .then_some(next)
                .capacity("borrowed ability slots exhausted");
            next += 1;
            slot
        });
        ability.used = was_used(&uses, ability);
        if ability.link.is_none() {
            ability.link = grant.pair(ability.slot_row());
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn assign_slot<W: CharacteristicWorld + ?Sized>(
    world: &W,
    rows: &mut Vec<SlotRow>,
    ability: &mut Descriptor,
) {
    let mut desired = ability.slot_row();
    debug_assert!(desired.inherited.is_some());
    ability.slot = if let Some(old) = legality_work::rows(rows)
        .iter()
        .find(|row| row.matches(desired))
    {
        old.slot
    } else {
        desired.slot = next_identity(rows, desired.source);
        rows.push(desired);
        desired.slot
    };
    ability.used = was_used(&ability_evaluation::borrowed_uses(world), ability);
}

fn next_identity(rows: &[SlotRow], source: ObjectRef) -> u64 {
    let identity = legality_work::rows(rows)
        .iter()
        .filter(|row| row.source == source && row.inherited.is_some())
        .map(|row| row.link.map_or(row.slot, |link| row.slot.max(link.id)))
        .max()
        .map_or(INHERITED_SLOT_BASE, |previous| previous + 1);
    (identity < 2 * INHERITED_SLOT_BASE)
        .then_some(identity)
        .capacity("borrowed ability slots exhausted")
}

/// CR607.5: an uninterrupted set of granted abilities shares one link. A new
/// grant after losing it uses a different cohort even if its action slots match.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn assign_inherited_links(rows: &mut Vec<SlotRow>, abilities: &mut [Descriptor]) {
    legality_work::charge(abilities.len());
    for index in 0..abilities.len() {
        let ability = abilities[index];
        if ability.link.is_some() || !paired_ghost_activation(ability.definition, ability.ability) {
            continue;
        }
        let desired = ability.slot_row();
        legality_work::charge(abilities.len() - index - 1);
        let counterpart = ((index + 1)..abilities.len()).find(|&other| {
            let other = abilities[other];
            other.link.is_none()
                && other.ability != ability.ability
                && desired.shares_link_cohort(other.slot_row())
                && paired_ghost_activation(other.definition, other.ability)
        });
        let paired = counterpart.is_some();
        let id = legality_work::rows(rows)
            .iter()
            .filter(|row| row.shares_link_cohort(desired) && (paired || row.matches(desired)))
            .find_map(|row| {
                row.link
                    .filter(|link| link.live && link.paired == paired)
                    .map(|link| link.id)
            })
            .unwrap_or_else(|| next_identity(rows, ability.source));
        let link = Some(LinkCohort {
            id,
            paired,
            live: true,
        });
        abilities[index].link = link;
        remember_slot(rows, abilities[index].slot_row());
        if let Some(counterpart) = counterpart {
            abilities[counterpart].link = link;
            remember_slot(rows, abilities[counterpart].slot_row());
        }
    }
}

fn remember_slot(rows: &mut Vec<SlotRow>, row: SlotRow) {
    legality_work::charge(rows.len());
    if let Some(old) = rows.iter_mut().find(|old| old.matches(row)) {
        *old = row;
    } else {
        rows.push(row);
    }
}

// ReturnLinkedGhosts is the paired reader for one exact graveyard-exile
// template. Other acquired abilities retain their individual slot as origin.
fn paired_ghost_activation(definition: Card, index: u16) -> bool {
    let abilities = definition.activations();
    let Some(ability) = abilities.get(usize::from(index)) else {
        return false;
    };
    let writes = |ability: &ActivatedAbility| ability.program.contains(&Instruction::EXILE_LINKED);
    let reads =
        |ability: &ActivatedAbility| ability.program.contains(&Instruction::ReturnLinkedGhosts);
    (writes(ability) || reads(ability))
        && abilities.iter().filter(|ability| writes(ability)).count() == 1
        && abilities.iter().filter(|ability| reads(ability)).count() == 1
}

impl SlotRow {
    fn matches(&self, other: Self) -> bool {
        self.slot_identity() == other.slot_identity()
    }

    fn slot_identity(self) -> Self {
        Self {
            slot: 0,
            link: None,
            inherited: self
                .inherited
                .map(inherited_activations::Acquisition::slot_identity),
            ..self
        }
    }

    fn shares_link_cohort(&self, other: Self) -> bool {
        self.source == other.source
            && self.grantor == other.grantor
            && self.acquisition == other.acquisition
            && self.graveyard == other.graveyard
            && self.definition == other.definition
            && match (self.inherited, other.inherited) {
                (None, None) => true,
                (Some(left), Some(right)) => left.shares_link_cohort(right),
                _ => false,
            }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn refreshed_slots<W: CharacteristicWorld + ?Sized>(world: &W) -> SlotRows {
    let has_inheritance = inherited_activations::has_provider(world);
    if world.borrowed_slots().is_empty()
        && world.graveyard_borrowing().is_empty()
        && world.game().state.borrowed_links.is_none()
        && !has_inheritance
    {
        return None;
    }
    let mut rows: Vec<_> = world
        .borrowed_slots()
        .iter()
        .copied()
        .filter(|row| {
            world.object(row.source.card).zone == Zone::Battlefield
                && world.reference(row.source.card) == row.source
        })
        .map(|mut row| {
            if let Some(link) = &mut row.link {
                link.live = false;
            }
            row
        })
        .collect();
    // Inventory assigns every non-inherited identity exactly one slot in
    // its source's namespace. Refresh by that slot without scanning prior
    // acquisitions again for each retained or newly borrowed ability.
    let mut positions = linear::IdMap::<linear::IdIndex>::default();
    for (i, row) in rows.iter().enumerate() {
        if row.inherited.is_none() {
            positions
                .entry(linear::identity(Some(row.source)))
                .insert(u128::from(row.slot), i);
        }
    }
    for id in source_ids(world, true) {
        for ability in inventory(world, id, InventoryStage::Registry) {
            let row = ability.slot_row();
            let slots = positions.entry(linear::identity(Some(row.source)));
            if let Some(index) = slots.insert(u128::from(row.slot), rows.len()) {
                debug_assert!(rows[index].matches(row));
                rows[index] = row;
            } else {
                rows.push(row);
            }
        }
    }
    if has_inheritance {
        for object in &ability_evaluation::evaluate_inherited(world).result.objects {
            for &ability in &object.inherited {
                remember_slot(&mut rows, ability.slot_row());
            }
        }
    }
    if rows == world.borrowed_slots() {
        return world.borrowed_slots_state().clone();
    }
    (!rows.is_empty()).then(|| rows.into())
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn refresh_inherited_link_continuity(&mut self) {
        if self
            .borrowed_slots()
            .iter()
            .any(|row| row.link.is_some_and(|link| link.live))
        {
            self.state.borrowed_slots = refreshed_slots(self);
        }
    }

    pub(super) fn exile_and_borrow_activated_abilities(&mut self, item: &SpellView) {
        let ids: Vec<_> = item
            .targets
            .iter()
            .filter(|bound| self.same_target_object(**bound))
            .filter_map(|bound| match bound.target {
                Target::Card(id) => Some(id),
                _ => None,
            })
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.remember_borrowed_exile(item, event.after, false);
            }
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn remember_borrowed_exile(
        &mut self,
        item: &SpellView,
        exiled: ObjectRef,
        shared: bool,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.object.card)
            || self.object_ref(source.object.card) != source.object
        {
            return;
        }
        let width = DONOR_SLOT_WIDTH;
        let first_slot = graveyard_borrowing::next_slot(self, source.object);
        first_slot
            .checked_add(width)
            .capacity("borrowed activation capacity exhausted");
        self.state
            .borrowed_links
            .get_or_insert_default()
            .push(Link {
                source: source.object,
                origin: item.source_ability_origin,
                exiled,
                first_slot,
                width,
                once_per_turn: false,
                shared,
                craft: false,
                chosen_cohort: None,
            });
    }

    pub(super) fn select_linked_creature_abilities(&mut self, item: &SpellView, exiled: ObjectRef) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        // An acquired choice can read its own paired exiles. The static
        // ability of the recipient is linked only to its printed choice.
        if item.linked_activation_cohort().is_some() {
            return;
        }
        let origin = item.source_ability_origin;
        let same_choice = |link: &Link| {
            link.source == source && link.origin == origin && link.chosen_cohort.is_some()
        };
        if self.state.borrowed_links.as_ref().is_some_and(|links| {
            links
                .iter()
                .any(|link| same_choice(link) && link.exiled == exiled)
        }) {
            return;
        }
        let timestamp = self.next_role_timestamp();
        assert!(
            timestamp < CHOSEN_LINK_COHORT_BASE,
            "linked creature grant capacity"
        );
        let first_slot = graveyard_borrowing::next_slot(self, source);
        let links = self.state.borrowed_links.get_or_insert_default();
        links.retain(|link| !same_choice(link));
        links.push(Link {
            source,
            origin,
            exiled,
            first_slot,
            width: DONOR_SLOT_WIDTH,
            once_per_turn: false,
            shared: false,
            craft: false,
            chosen_cohort: Some(CHOSEN_LINK_COHORT_BASE + timestamp),
        });
        self.register_chosen_link_triggers(source.card);
    }
    pub(super) fn borrowed_descriptor(
        &self,
        card: CardId,
        exiled: ObjectRef,
        index: u16,
    ) -> Descriptor {
        abilities(self, card)
            .into_iter()
            .find(|a| a.inherited.is_none() && a.donor == exiled && a.ability == index)
            .or_rollback("legal borrowed activation")
    }
    pub(super) fn borrowed_activation_item(
        &mut self,
        actor: Player,
        card: CardId,
        exiled: ObjectRef,
        index: u16,
    ) -> SpellView {
        self.refresh_graveyard_borrowing();
        let descriptor = self.borrowed_descriptor(card, exiled, index);
        self.begin_borrowed_activation(actor, descriptor)
    }
    pub(super) fn inherited_activation_item(
        &mut self,
        actor: Player,
        source: ObjectRef,
        slot: u64,
    ) -> SpellView {
        self.state.borrowed_slots = refreshed_slots(self);
        let descriptor = inherited_activations::descriptor(self, source, slot)
            .or_rollback("legal inherited activation");
        self.begin_borrowed_activation(actor, descriptor)
    }
    fn begin_borrowed_activation(&mut self, actor: Player, descriptor: Descriptor) -> SpellView {
        let mut item = self.borrowed_activation_packet(actor, descriptor);
        item.id = self.next_stack_id();
        self.state.passes = 0;
        item
    }
    pub(super) fn borrowed_activation_packet(
        &self,
        actor: Player,
        descriptor: Descriptor,
    ) -> SpellView {
        let mut item = self.activation_packet(actor, descriptor.source.card, descriptor.ability);
        item.attachment_trigger = descriptor.attachment.map(Box::new);
        item.set_source_definition(descriptor.definition);
        item.source
            .as_mut()
            .or_rollback("borrowed activation source")
            .text_changes = descriptor.words;
        if descriptor.inherited.is_some() {
            item.source_quantity_lki = None;
            item.source_transform = descriptor
                .rules()
                .program
                .contains(&Instruction::TransformSource)
                .then(|| self.transform_serial(descriptor.source));
        }
        self.bind_activation_source_quantities(&mut item, descriptor.rules().program);
        item.source_copy_recipe = Some(Box::new(
            self.copiable_recipe(
                item.source
                    .or_rollback("activated ability has source")
                    .object,
            ),
        ));
        item.borrowed_slot = Some(descriptor.slot);
        let cohort = descriptor.link_cohort();
        item.acquired_link_cohort = (cohort != descriptor.slot).then_some(cohort);
        item
    }
    pub(super) fn activate_borrowed_mana(
        &mut self,
        mut item: SpellView,
        counters: Counters,
        payment: Mana,
        production: Mana,
    ) {
        if self.start_direct_mana_output(item.clone(), counters.clone(), payment, production) {
            return;
        }
        let source = item.source.or_rollback("activated ability has source");
        let actor = item.controller;
        let quality = self
            .announced_mana_quality(&item, Some(production))
            .map(|(_, quality)| quality);
        if let Some(phase) = self.pay_activation(&mut item, payment, counters) {
            self.suspend_activation_payment(
                item,
                phase,
                ActivationCostRoute::Printed,
                activations::ActivationPaymentCompletion::DirectMana {
                    actor,
                    card: source.id,
                    production,
                    quality,
                },
            );
        } else {
            self.add_mana_tap_event(
                actor,
                source.object,
                item.tap_mana_bonus(self),
                production,
                quality,
            );
            self.committed_mana_followups(&item);
            self.reopen_evidence_after_mana_sacrifice(source.id);
        }
    }
    pub(super) fn record_borrowed_use(&mut self, source: ObjectRef, slot: u64, lifetime: bool) {
        if !self.state.borrowed_uses.as_ref().is_some_and(|rows| {
            rows.iter().any(|row| {
                row.source == source
                    && row.slot == slot
                    && (row.lifetime || row.turn == self.state.turn)
            })
        }) {
            self.state.borrowed_uses.get_or_insert_default().push(Use {
                source,
                slot,
                turn: self.state.turn,
                lifetime,
            });
        }
    }
    pub(super) fn forget_borrowed_source(&mut self, source: ObjectRef) {
        graveyard_borrowing::forget(&mut self.state.graveyard_borrowing, source);
        if let Some(rows) = &mut self.state.borrowed_slots {
            rows.retain(|row| row.source != source);
            if rows.is_empty() {
                self.state.borrowed_slots = None;
            }
        }
        if let Some(rows) = &mut self.state.borrowed_links {
            rows.retain(|row| row.source != source);
            if rows.is_empty() {
                self.state.borrowed_links = None;
            }
        }
        if let Some(rows) = &mut self.state.borrowed_uses {
            rows.retain(|row| row.source != source);
            if rows.is_empty() {
                self.state.borrowed_uses = None;
            }
        }
    }
    pub(super) fn borrowed_ability_views(&self) -> Vec<BorrowedAbilityView> {
        source_ids(self, false)
            .into_iter()
            .flat_map(|id| inventory(self, id, InventoryStage::Live))
            .filter(|a| a.zone == Zone::Exile)
            .map(|a| BorrowedAbilityView {
                source: a.source,
                grantor: a.grantor,
                exiled: a.donor,
                definition: a.definition,
                ability: a.ability,
                slot: a.slot,
                used: a.used,
                acquired_once_per_turn: a.once_per_turn,
            })
            .collect()
    }
    pub(super) fn graveyard_borrowed_ability_views(
        &self,
    ) -> Option<Vec<GraveyardBorrowedAbilityView>> {
        let rows: Vec<_> = self
            .state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.state.objects[id as usize]
                    .card
                    .graveyard_activation_scope()
                    .is_some()
            })
            .flat_map(|id| inventory(self, id, InventoryStage::Live))
            .filter(|a| a.zone == Zone::Graveyard)
            .map(|a| GraveyardBorrowedAbilityView {
                source: a.source,
                graveyard: a.donor,
                definition: a.definition,
                ability: a.ability,
                slot: a.slot,
                used: a.used,
            })
            .collect();
        (!rows.is_empty()).then_some(rows)
    }
    pub(super) fn visit_borrowed_activations(
        &self,
        card: CardId,
        actor: Player,
        sorcery: bool,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        let opposing = object.controller != actor;
        let local_inheritance =
            std::cell::LazyCell::new(|| inherited_activations::has_local_inheritance(self, card));
        let may_inherit = || {
            if opposing {
                *local_inheritance
            } else {
                inherited_activations::may_receive(self, card)
            }
        };
        if (!object.card.borrows_activations() && !may_inherit() && !has_shared_links(self))
            || CharacteristicWorld::activation_prohibited(self, actor, card)
        {
            return false;
        }
        // Other permanents grant only loyalty abilities through the inherited
        // path. An opposing actor needs a local inheritance source.
        let descriptors = if opposing && !*local_inheritance {
            inventory(self, card, InventoryStage::Live)
        } else {
            abilities(self, card)
        };
        let mut ready_object = *object;
        ready_object.used_abilities = 0;
        let mut taps = linear::IdMap::<IntrinsicTap>::default();
        for descriptor in &descriptors {
            if proposed.is_some_and(|action| !descriptor.requested(action)) {
                continue;
            }
            let ability = descriptor.rules();
            if (opposing && ability.origin != ActivationOrigin::BattlefieldAnyPlayer)
                || self.enchanted_activation_prohibited(actor, ability)
            {
                continue;
            }
            let mut proof = descriptor.graveyard_tap_key().map(|key| taps.entry(key));
            if let Some(result) = &mut proof {
                match result {
                    IntrinsicTap::Unchecked => **result = IntrinsicTap::Unavailable,
                    IntrinsicTap::Unavailable => continue,
                    IntrinsicTap::Available(output) => {
                        if emit(descriptor.mana_action(Counters::default(), None, *output)) {
                            return true;
                        }
                        continue;
                    }
                }
            }
            let readiness = self.activation_readiness(actor, ability);
            if activations::pure_loyalty_placement_prohibited(
                self,
                actor,
                descriptor.source,
                &readiness,
            ) {
                continue;
            }
            if !self.power_up_available(
                descriptor.source,
                descriptor.definition,
                descriptor.ability,
                Some(descriptor.slot),
            ) || descriptor.used && (descriptor.once_per_turn || readiness.has_use_limit())
            {
                continue;
            }
            if !self.activation_guard_in_text(ability.guard, card, actor, descriptor.words)
                || (descriptor.mana_production().is_none()
                    && (self.nonmana_actions_prohibited()
                        || self.named_activation_prohibited(card)
                        || CharacteristicWorld::attached_nonmana_activation_prohibited(self, card)))
                || !Self::object_activation_available_with_kinds(
                    self,
                    card,
                    &ready_object,
                    self.counter_amounts(card),
                    self.current_kinds(card),
                    self.state.players[actor.index()].life,
                    &readiness,
                    0,
                    actor,
                    self.loyalty_timing(card, ability, actor, sorcery),
                )
            {
                continue;
            }
            if self.visit_activation_counter_payments(
                actor,
                ability,
                self.counter_amounts(card),
                |counter_payment| {
                    if let Some(production) = descriptor.mana_production() {
                        let packet = self.borrowed_activation_packet(actor, *descriptor);
                        return self.visit_activation_mana_outputs(
                            production,
                            card,
                            descriptor.definition,
                            descriptor.ability,
                            descriptor.words,
                            |production| {
                                if !self.mana_packet_fundable(
                                    &packet,
                                    counter_payment.clone(),
                                    production,
                                ) {
                                    return false;
                                }
                                if let Some(result) = &mut proof {
                                    debug_assert_eq!(counter_payment, Counters::default());
                                    **result = IntrinsicTap::Available(production);
                                }
                                emit(descriptor.mana_action(
                                    counter_payment.clone(),
                                    None,
                                    production,
                                ))
                            },
                        );
                    }
                    let packet = self.borrowed_activation_packet(actor, *descriptor);
                    let targets_available = ability.declares_target_value_x()
                        || ability.modes().map_or_else(
                            || self.item_targets_available(&packet, self.target_spec(&packet)),
                            |modes| {
                                modes.iter().enumerate().any(|(index, mode)| {
                                    self.item_mode_eligible(&packet, index)
                                        && self.modal_choice_unused(&packet, index)
                                        && self.item_targets_available(&packet, mode.targets)
                                })
                            },
                        );
                    if !targets_available
                        || !self
                            .initial_activation_packet_target_fundable(&packet, &counter_payment)
                    {
                        return false;
                    }
                    emit(if descriptor.inherited.is_some() {
                        Action::AnnounceInheritedAbility {
                            source: descriptor.source,
                            slot: descriptor.slot,
                            counter_payment,
                        }
                    } else if descriptor.zone == Zone::Graveyard {
                        Action::AnnounceGraveyardBorrowedAbility {
                            card,
                            graveyard: descriptor.donor,
                            ability: descriptor.ability,
                            counter_payment,
                        }
                    } else {
                        Action::AnnounceBorrowedAbility {
                            card,
                            exiled: descriptor.donor,
                            ability: descriptor.ability,
                            counter_payment,
                        }
                    })
                },
            ) {
                return true;
            }
        }
        false
    }
}
