//! Immutable characteristic evaluation scoped to one borrowed game world.
//! None records a computed no-removal result. The borrow prevents mutation until
//! every dependent view has finished; views may retain explicit event witnesses.
use super::ability_evaluation::AbilityEvaluation;
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{
    CreatureType, LiveStatRecipients, LiveStatValue, LiveStaticEffect, RoleKind,
    StaticAbilityFragment,
};
use std::cell::{LazyCell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ops::RangeBounds;

#[cfg(feature = "test-support")]
thread_local! {
    static OBSERVED_CHARACTERISTICS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LAYERED_STAT_WORK: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    static CONTRIBUTOR_KEYWORD_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ATTACHMENT_EFFECT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    /// Visible rows requiring a full evaluation since the last read.
    pub fn take_observed_characteristic_work() -> usize {
        OBSERVED_CHARACTERISTICS.replace(0)
    }

    pub fn take_layered_stat_work() -> (usize, usize) {
        LAYERED_STAT_WORK.replace((0, 0))
    }

    pub fn take_attachment_effect_rows() -> usize {
        ATTACHMENT_EFFECT_ROWS.replace(0)
    }

    pub fn take_contributor_keyword_rows() -> usize {
        CONTRIBUTOR_KEYWORD_ROWS.replace(0)
    }
}

#[cfg(feature = "test-support")]
pub(super) fn record_creature_stat_walk() {
    let (sources, counts) = LAYERED_STAT_WORK.get();
    LAYERED_STAT_WORK.set((sources, counts + 1));
}

#[derive(Default)]
struct StatProviderIndex {
    shared: Vec<(usize, CardId)>,
    controlled: Option<Box<[FixedBonuses; 2]>>,
    // Fixed modifiers shared by the face-down creatures of each controller.
    face_down: Option<Box<[FixedBonuses; 2]>>,
    legendary: Option<Box<[FixedBonuses; 2]>>,
    controlled_subtypes: Option<Box<[SubtypeBonuses; 2]>>,
    // Each local source keeps its position relative to the shared providers.
    local_positions: linear::IdMap<Vec<(usize, CardId)>>,
}

type SubtypeBonuses = BTreeMap<CreatureType, FixedBonuses>;

// Nonnegative additions can be combined only between two ordinary providers.
// Prefixes use registry slots so a local modifier splits just its recipient's
// interval, even when many unrelated local and shared grants alternate.
#[derive(Default)]
struct FixedBonuses {
    prefixes: Vec<(usize, Stats)>,
    by_source: linear::IdMap<(usize, Stats)>,
}

impl FixedBonuses {
    fn add(&mut self, slot: usize, bonus: Stats, exclude: Option<ObjectRef>) {
        let mut total = self.prefixes.last().map_or(Stats::default(), |row| row.1);
        total += bonus;
        self.prefixes.push((slot, total));
        if exclude.is_some() {
            let own = self.by_source.entry(linear::identity(exclude));
            own.0 = slot;
            own.1 += bonus;
        }
    }

    fn before(&self, end: usize) -> Stats {
        let n = if self.prefixes.last().is_none_or(|row| row.0 < end) {
            self.prefixes.len()
        } else {
            self.prefixes.partition_point(|&(slot, _)| {
                legality_work::charge(1);
                slot < end
            })
        };
        self.prefixes[..n]
            .last()
            .map_or(Stats::default(), |row| row.1)
    }

    fn between(&self, start: usize, end: usize, recipient: ObjectRef) -> Stats {
        if self.prefixes.first().is_none_or(|row| row.0 >= end)
            || self.prefixes.last().is_some_and(|row| row.0 < start)
        {
            return Stats::default();
        }
        let total = self.before(end);
        let mut excluded = if start == 0 {
            Stats::default()
        } else {
            self.before(start)
        };
        if let Some(&(slot, own)) = self.by_source.get(linear::identity(Some(recipient)))
            && (start..end).contains(&slot)
        {
            excluded += own;
        }
        Stats {
            power: total
                .power
                .checked_sub(excluded.power)
                .capacity("power representation exhausted"),
            toughness: total
                .toughness
                .checked_sub(excluded.toughness)
                .capacity("toughness representation exhausted"),
        }
    }
}

// Keep signed and unusually large modifiers in their original checked loop.
fn can_sum_fixed(stats: Stats) -> bool {
    u32::try_from(stats.power).is_ok() && u32::try_from(stats.toughness).is_ok()
}

// Only a controller-wide quantity is constant across all of these recipients.
// The 'other' form excludes the recipient, even if the provider is animated.
fn legendary_scale(fragment: &StaticAbilityFragment) -> Option<(Stats, bool)> {
    use StaticAbilityFragment::*;
    match *fragment {
        ControlledLegendaryCreatureScaling {
            value: StatValue::LegendaryCreaturesYouControl,
            stats,
        } => Some((stats, false)),
        ControlledLegendaryCreatureBonusPerOther(stats) => Some((stats, true)),
        _ => None,
    }
}

// A single, unconditional controller filter has the same value for every
// creature on that side. Exclude the exact provider for "other" bonuses.
fn controlled_bonus(fragment: &StaticAbilityFragment) -> Option<(Stats, bool)> {
    let StaticAbilityFragment::CreatureGroupBonus {
        filters: [filter],
        stats,
    } = fragment
    else {
        return None;
    };
    (matches!(*filter, CreatureFilter::YOURS | CreatureFilter::OTHER_YOURS)
        && can_sum_fixed(*stats))
    .then_some((*stats, filter.other))
}

// Only a single exact subtype predicate can be grouped this way. Unions
// apply once even when multiple types match, so keep them in the normal loop.
fn controlled_subtype_bonus(
    fragment: &StaticAbilityFragment,
) -> Option<(CreatureType, Stats, bool)> {
    let StaticAbilityFragment::CreatureGroupBonus { filters, stats } = *fragment else {
        return None;
    };
    let [filter] = filters else { return None };
    if !can_sum_fixed(stats) {
        return None;
    }
    // Both wordings have the same recipients here. A noncreature on
    // the battlefield has no power or toughness (CR 208.3).
    let (kind, _) = ability_evaluation::controlled_subtype_filter(*filter)?;
    Some((kind, stats, filter.other))
}

#[derive(Clone, Copy)]
struct LiveBaseCandidate {
    timestamp: u64,
    slot: (usize, usize),
    source: ObjectRef,
    value: LiveStatValue,
}

impl LiveBaseCandidate {
    fn priority(self) -> (u64, std::cmp::Reverse<(usize, usize)>) {
        (self.timestamp, std::cmp::Reverse(self.slot))
    }
}

#[derive(Default)]
struct LiveStatIndex {
    enchanted_player_bases: [[Option<LiveBaseCandidate>; 2]; 2],
    bases: Vec<(usize, usize)>,
    bonuses: Vec<(usize, usize)>,
    // Prefixes are split at ordinary bonuses so signed additions stay ordered.
    controlled_colors: Option<Box<[[FixedBonuses; 5]; 2]>>,
    keywords: Vec<(usize, usize)>,
    blockers: Vec<(usize, usize)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct ContributorProviders {
    attachments: linear::IdMap<Vec<CardId>>,
    keywords: Vec<CardId>,
    pub(super) protections: Vec<CardId>,
    protection_attachments: linear::IdMap<Vec<CardId>>,
    pub(super) activations: ActivationProviders,
    pub(super) graveyard_origins: Vec<CardId>,
    pub(super) entry_prohibitions: Vec<CardId>,
}

/// Candidates in static registry order. A provider appears once per applicable
/// list even when several of its fragments contribute to the same query.
/// Eligibility, costs and layer-six availability remain recipient-specific.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct ActivationProviders {
    pub(super) reductions: Vec<CardId>,
    pub(super) taxes: Vec<CardId>,
    pub(super) prohibitions: Vec<CardId>,
    pub(super) turn_restrictions: Vec<CardId>,
    pub(super) mana_templates: Vec<CardId>,
    tap_mana: Vec<(usize, CardId)>,
    creature_tap_mana: BTreeMap<(usize, &'static str), Vec<(usize, CardId)>>,
    pub(super) loyalty: Vec<CardId>,
    pub(super) spending: Vec<CardId>,
    pub(super) haste: Vec<CardId>,
}

impl ActivationProviders {
    fn record(&mut self, source: CardId, definition: Card, fragment: &StaticAbilityFragment) {
        use StaticAbilityFragment::*;
        let candidates = match fragment {
            ControlledActivationReduction { .. }
            | ControllerNonmanaActivationReduction { .. }
            | GraveyardCreatureActivationReduction(_) => &mut self.reductions,
            OpponentPlaneswalkerLoyaltyActivationTax(_)
            | OpponentNonmanaActivationTaxDuringOwnTurn(_)
            | NamedActivationGenericIncrease(_)
            | NamedNonmanaActivationGenericIncrease(_) => &mut self.taxes,
            ActivatedPermanentKindsProhibited(_)
            | OpponentActivatedPermanentKindsProhibited(_)
            | AttachedActivationsProhibited
            | EntryChosenPermanentActivationsProhibited => &mut self.prohibitions,
            StaticCastRestriction(mask) if mask & 2 != 0 => &mut self.turn_restrictions,
            GrantOtherPlaneswalkersSourceLoyaltyAbilities => &mut self.loyalty,
            SpendManaAsAnyColor | SpendAnyColorForCreatureActivations => &mut self.spending,
            ActivateControlledCreaturesAsHaste => &mut self.haste,
            // Include other-only grants. Eligibility is checked on the actual pair.
            _ if fragment
                .controlled_subtype_mana_template(definition, true)
                .is_some() =>
            {
                &mut self.mana_templates
            }
            _ => return,
        };
        // The registry visits all fragments of one source together.
        if candidates.last() != Some(&source) {
            candidates.push(source);
        }
    }

    /// Merge only relevant lists, preserving registry order even for a
    /// changeling that qualifies for several different subtype grants.
    pub(super) fn taps_for(
        &self,
        world: &(impl CharacteristicWorld + ?Sized),
        id: CardId,
        creature_types: Option<GrantedSubtypes>,
    ) -> std::borrow::Cow<'_, [(usize, CardId)]> {
        use std::borrow::Cow;
        let mut rows = Cow::Borrowed(legality_work::rows(&self.tap_mana));
        let Some(subtypes) = creature_types else {
            return rows;
        };
        let seat = world.object(id).controller.index();
        for (&(controller, subtype), providers) in &self.creature_tap_mana {
            legality_work::charge(1);
            if seat != controller || !subtypes.has(world.definition(id), subtype) {
                continue;
            }
            let providers = legality_work::rows(providers);
            if rows.is_empty() {
                rows = Cow::Borrowed(providers);
            } else {
                rows.to_mut().extend_from_slice(providers);
            }
        }
        if let Cow::Owned(combined) = &mut rows {
            linear::order(combined, |&(slot, _)| slot as u128);
        }
        rows
    }

    pub(super) fn has_creature_taps(&self) -> bool {
        !self.creature_tap_mana.is_empty()
    }
}

impl ContributorProviders {
    pub(super) fn attachments_for(&self, target: ObjectRef) -> &[CardId] {
        self.attachments
            .get(linear::identity(Some(target)))
            .map_or(&[], |sources| legality_work::rows(sources))
    }

    /// An iterator can outlive the local handle to an immutable query index.
    /// Debit the list once, then use point reads in attachment order.
    pub(super) fn attachment_ids(
        self: std::rc::Rc<Self>,
        target: ObjectRef,
    ) -> impl Iterator<Item = CardId> {
        let key = linear::identity(Some(target));
        let length = self.attachments_for(target).len();
        (0..length).map(move |slot| {
            self.attachments
                .get(key)
                .or_rollback("attachment provider index")[slot]
        })
    }

    pub(super) fn protection_attachments_for(&self, target: ObjectRef) -> &[CardId] {
        self.protection_attachments
            .get(linear::identity(Some(target)))
            .map_or(&[], |sources| legality_work::rows(sources))
    }

    fn attachment_index(world: &(impl CharacteristicWorld + ?Sized)) -> linear::IdMap<Vec<CardId>> {
        let mut attachments: linear::IdMap<Vec<CardId>> = linear::IdMap::default();
        for &source in legality_work::rows(world.attachment_sources()) {
            let object = world.object(source);
            if object.zone == Zone::Battlefield
                && let Some(target) = object.attached_to
            {
                attachments
                    .entry(linear::identity(Some(target)))
                    .push(source);
            }
        }
        attachments
    }
    pub(super) fn new(world: &(impl CharacteristicWorld + ?Sized)) -> std::rc::Rc<Self> {
        let attachments = Self::attachment_index(world);
        let keywords = world
            .static_source_candidates()
            .into_iter()
            .filter(|&source| {
                world
                    .recipe(source)
                    .definition
                    .static_fragments()
                    .any(|fragment| battlefield_keywords(fragment).is_some())
            })
            .collect();
        let mut protections = Vec::new();
        let mut protection_attachments: linear::IdMap<Vec<CardId>> = linear::IdMap::default();
        let mut activations = ActivationProviders::default();
        let mut graveyard_origins = Vec::new();
        let mut entry_prohibitions = Vec::new();
        for (slot, &source) in world.static_sources().iter().enumerate() {
            let mut global = false;
            let mut attached = false;
            let mut taps = None;
            let mut graveyard = false;
            let mut entry = false;
            let definition = world.definition(source);
            for fragment in definition.static_fragments() {
                activations.record(source, definition, fragment);
                match fragment {
                    StaticAbilityFragment::PlayLandFromGraveyard
                    | StaticAbilityFragment::PlayFromGraveyardDuringOwnTurn
                    | StaticAbilityFragment::EmblemPlayPermanentFromGraveyard
                    | StaticAbilityFragment::CastCyclingSpellsFromGraveyard
                    | StaticAbilityFragment::OpponentGraveyardLandPlaysProhibited => {
                        graveyard = true
                    }
                    StaticAbilityFragment::GraveyardCreatureEntryProhibited
                    | StaticAbilityFragment::GraveyardPermanentEntryProhibited
                    | StaticAbilityFragment::NonlandEntryFromGraveyardOrLibraryProhibited
                    | StaticAbilityFragment::CreatureEntryFromGraveyardOrLibraryProhibited => {
                        entry = true
                    }
                    StaticAbilityFragment::TapMana { .. } => {
                        // Mixed providers stay in the shared list exactly once.
                        let recipients = ability_evaluation::grant_recipients(fragment);
                        taps = match taps {
                            None => recipients,
                            _ if taps == recipients => taps,
                            _ => Some(ability_evaluation::LayerSixRecipients::General),
                        };
                    }
                    StaticAbilityFragment::PlayerProtectionFromOpponents
                    | StaticAbilityFragment::PlayerProtectionFromChosenName
                    | StaticAbilityFragment::OtherControlledSubtypeProtection { .. } => {
                        global = true
                    }
                    StaticAbilityFragment::AttachmentProtectionFromSubtype(_)
                    | StaticAbilityFragment::AttachmentColorProtectionPreservingAuras => {
                        attached = true
                    }
                    _ => {}
                }
            }
            if graveyard {
                graveyard_origins.push(source);
            }
            if entry {
                entry_prohibitions.push(source);
            }
            if let Some(recipients) = taps {
                let candidates = match recipients {
                    ability_evaluation::LayerSixRecipients::ControlledCreatureSubtype(subtype) => {
                        activations
                            .creature_tap_mana
                            .entry((world.object(source).controller.index(), subtype))
                            .or_default()
                    }
                    _ => &mut activations.tap_mana,
                };
                candidates.push((slot, source));
            }
            if global {
                protections.push(source);
            } else if attached && let Some(target) = world.object(source).attached_to {
                protection_attachments
                    .entry(linear::identity(Some(target)))
                    .push(source);
            }
        }
        std::rc::Rc::new(Self {
            attachments,
            keywords,
            protections,
            protection_attachments,
            activations,
            graveyard_origins,
            entry_prohibitions,
        })
    }
}

// These are the printed fragments interpreted by the additive provider loop
// in layered_stats. Other layers and linked attachments are evaluated separately.
fn supplies_additive_stats(fragment: &StaticAbilityFragment) -> bool {
    matches!(
        fragment,
        StaticAbilityFragment::DeathBaronLord
            | StaticAbilityFragment::ScalingModifier(_)
            | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
            | StaticAbilityFragment::ControlledCreaturesWithCounterBonus { .. }
            | StaticAbilityFragment::ControlledFaceDownCreatureBonus(_)
            | StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus { .. }
            | StaticAbilityFragment::ControlledMulticoloredCreatureBonus { .. }
            | StaticAbilityFragment::OtherControlledColorlessCreatureBonus(_)
            | StaticAbilityFragment::CreatureGroupTapStateBonus { .. }
            | StaticAbilityFragment::CreatureGroupBonus { .. }
            | StaticAbilityFragment::CreatureGroupScaling { .. }
            | StaticAbilityFragment::CreatureGroupRecipientScaling { .. }
            | StaticAbilityFragment::ControlledCreatureBonusPerSubtype { .. }
            | StaticAbilityFragment::NontokenCreatureBonusPerSameName
            | StaticAbilityFragment::ControlledLegendaryCreatureBonus(_)
            | StaticAbilityFragment::ControlledLegendaryCreatureBonusPerOther(_)
            | StaticAbilityFragment::OtherControlledLegendaryCreatureBonus(_)
            | StaticAbilityFragment::ControlledLegendaryCreatureScaling { .. }
    )
}

// These are the shared printed providers read by the fallback battlefield
// loop in base_keywords. Intrinsic, attached, and evaluated layer-six
// keywords have their own lookups.
fn battlefield_keywords(fragment: &StaticAbilityFragment) -> Option<Keywords> {
    use StaticAbilityFragment as F;
    Some(match *fragment {
        F::OwnTurnSourceAndKindCreatureWard { keywords, .. }
        | F::ControlledTransformedKeywordsAndWard { keywords, .. }
        | F::ControlledSubtypeUnionKeywords { keywords, .. }
        | F::ControlledAttackersWithoutSubtype { keywords, .. }
        | F::ControlledEquippedSubtypeKeywords { keywords, .. }
        | F::ConditionalEquippedCreatureKeywords { keywords, .. }
        | F::ControlledEquippedCreatureKeywords(keywords)
        | F::ControlledTappedKeywords { keywords, .. }
        | F::ControlledUntappedCreatureKeywords { keywords, .. }
        | F::OtherControlledLegendaryCreatureKeywords(keywords)
        | F::ControlledMulticoloredCreatureKeywords(keywords)
        | F::ControlledOtherTappedLegendaryCreatureKeywords { keywords, .. }
        | F::ControlledUntappedSubtypeKeywords { keywords, .. }
        | F::PlusOnePlacedKeywords { keywords, .. } => keywords,
        F::GrantRiotToOtherControlledSubtype(_) => Keywords::RIOT,
        F::DeathBaronLord => Keywords::DEATHTOUCH,
        F::KeywordGrant(grant) | F::StaticRuleGrant(grant) => grant.keywords,
        F::CounterKeywords(grant) | F::CounterRule(grant) => grant.keywords,
        _ => return None,
    })
}

#[derive(Default)]
struct AttackHaste {
    source_only: linear::IdSet,
    shared: Vec<(crate::cards::KeywordGrant, Player, Option<CardId>)>,
    multicolored: Option<ObjectRef>,
    counter: Option<(ObjectRef, crate::cards::CounterGrant)>,
    equipped: bool,
    modified: bool,
    possible_for_all: bool,
}

/// When no relevant effects apply, the early layers depend only on the
/// definition and zone class. Never retain an object, player view or choice.
/// A slot collision costs a miss. Every hit checks the full key.
#[derive(Clone, Copy, PartialEq, Eq)]
struct LayerKey {
    card: Card,
    battlefield: bool,
    // Tests may temporarily install different rules for the same Card.
    #[cfg(feature = "test-support")]
    rules: Option<*const crate::cards::authored::CardRules>,
}

#[derive(Clone, Copy)]
struct ObservedLayers {
    key: LayerKey,
    name: &'static str,
    kinds: u16,
    subtypes: GrantedSubtypes,
    colors: u8,
    snow: bool,
    effective_legendary: Option<bool>,
    // Battlefield stats and keywords are always live.
    keywords: Keywords,
    stats: Stats,
}

const OBSERVATION_SLOTS: usize = 128;
thread_local! {
    static OBSERVED: [std::cell::Cell<Option<ObservedLayers>>; OBSERVATION_SLOTS] =
        const { [const { std::cell::Cell::new(None) }; OBSERVATION_SLOTS] };
}

/// Dirty dependencies are checked against the borrowed world, never against
/// revision numbers. Siblings, rewinds and in-progress transactions can all
/// have the same revision. A dirty row takes the ordinary layered path.
impl CharacteristicQuery<'_> {
    fn reusable_layers(&self, id: CardId) -> Option<LayerKey> {
        let object = self.object(id);
        let card = object.card;
        let battlefield = object.zone == Zone::Battlefield;
        if !matches!(
            object.zone,
            Zone::Battlefield | Zone::Hand | Zone::Graveyard | Zone::Exile
        ) || self.stored_recipe(id).is_some()
            || self.face_down(id)
            || (object.zone == Zone::Exile && self.game.exiled_face_down(self.reference(id)))
            || card.room().is_some()
            || !card.static_ability_groups().is_empty()
        {
            return None;
        }

        let roles = self.roles();
        // Global type/color providers affect permanents and can also
        // change the types of cards in other zones.
        if roles.is_some_and(|r| !r.characteristic_sources.is_empty()) {
            return None;
        }
        if battlefield {
            // Effects outside the type provider index. Local animations and
            // subtype replacements invalidate just the affected incarnation.
            if self.has_attachment_sources()
                || self.game.state.crew.is_some()
                || object.cast_marker == Some(CastMarker::Impending)
                || roles.is_some_and(|r| {
                    !r.source_linked_effects.is_empty()
                        || !r.basic_land_types.is_empty()
                        || !r.ability_removal_sources.is_empty()
                        || r.returned_auras.is_some()
                        || (!r.animations.is_empty()
                            && ability_evaluation::animation_rows(self, self.reference(id))
                                .next()
                                .is_some())
                        || (!r.creature_types.is_empty()
                            && ability_evaluation::creature_type_rows(self, self.reference(id))
                                .next()
                                .is_some())
                })
                || (card.is_creature()
                    && !self.game.state.static_sources.is_empty()
                    && ability_evaluation::creature_subtype_sources(
                        self.world,
                        object.controller,
                        || 0,
                    )
                    .next()
                    .is_some())
            {
                return None;
            }
        } else {
            // Outside play, the remaining dependencies after excluding static
            // fragments (including dynamic stats) are local modifiers, counters
            // and cross-zone grants from the owner's permanents.
            if object.growth != Stats::default()
                || object.gained_keywords != Keywords::NONE
                || self.counter_amounts(id).has_any()
            {
                return None;
            }
            if card.is_creature()
                && object.is_card()
                && (roles.is_some() || !self.entry_values().is_empty())
            {
                let grants = ability_evaluation::cross_zone_creature_subtypes(
                    self.world,
                    object.owner,
                    || subtypes::collect_cross_zone_creature_subtypes(self.world, object.owner),
                );
                if grants != Default::default() {
                    return None;
                }
            }
        }
        Some(LayerKey {
            card,
            battlefield,
            #[cfg(feature = "test-support")]
            rules: crate::cards::authored::rules(card).map(std::ptr::from_ref),
        })
    }

    pub(super) fn observed_object_view(&self, id: CardId) -> ObjectView {
        if legality_work::metered() {
            return self.object_view(id);
        }
        let origin = self.object_provided_origin(id);
        let key = self.reusable_layers(id);
        let slot = key
            .map(|key| (2 * key.card.index() + usize::from(key.battlefield)) % OBSERVATION_SLOTS);
        if let Some(slot) = slot
            && let Some(layers) = OBSERVED.with(|rows| rows[slot].get())
            && Some(layers.key) == key
        {
            return self.object_view_with::<true>(id, Some(&layers), origin);
        }
        #[cfg(feature = "test-support")]
        OBSERVED_CHARACTERISTICS.set(OBSERVED_CHARACTERISTICS.get() + 1);
        let view = self.object_view_with::<true>(id, None, origin);
        if let (Some(key), Some(slot)) = (key, slot) {
            let layers = ObservedLayers {
                key,
                name: view.name,
                kinds: view.kinds,
                subtypes: view.granted_subtypes,
                colors: view.colors,
                snow: view.snow,
                effective_legendary: view.effective_legendary,
                keywords: if key.battlefield {
                    Keywords::NONE
                } else {
                    view.keywords
                },
                stats: if key.battlefield {
                    Stats::default()
                } else {
                    Stats {
                        power: view.power,
                        toughness: view.toughness,
                    }
                },
            };
            OBSERVED.with(|rows| rows[slot].set(Some(layers)));
        }
        view
    }
}

/// Count identical effective creature type sets together. Multiple matching
/// subtypes still identify one creature. Controller changes invalidate the
/// whole borrowed query, including the two per-seat totals.
#[derive(Default)]
struct SharedTypeCounts {
    by_object: Vec<subtypes::CreatureTypeSet>,
    grants: Vec<Option<GrantedSubtypes>>,
    population: std::collections::HashMap<subtypes::CreatureTypeSet, [usize; 2]>,
    totals: RefCell<std::collections::HashMap<subtypes::CreatureTypeSet, [usize; 2]>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct CharacteristicQuery<'a, W: CharacteristicWorld + ?Sized = Game> {
    world: &'a W,
    game: &'a Game,
    evaluation: Option<std::rc::Rc<AbilityEvaluation>>,
    mana_layers: OnceCell<Option<std::rc::Rc<AbilityEvaluation>>>,
    attackers: OnceCell<linear::IdIndex>,
    source_terms: RefCell<linear::IdMap<Vec<(StatValue, i128)>>>,
    read_stat_sources: std::cell::Cell<bool>,
    stat_providers: OnceCell<Option<StatProviderIndex>>,
    chosen_stat_sources: OnceCell<Box<[entry_choices::ChoiceRow]>>,
    read_keyword_sources: std::cell::Cell<bool>,
    contributor_providers: OnceCell<std::rc::Rc<ContributorProviders>>,
    live_stat_index: OnceCell<LiveStatIndex>,
    recipient_grants: OnceCell<Option<std::rc::Rc<ability_evaluation::RecipientGrants>>>,
    attachment_index: OnceCell<Box<linear::IdMap<Vec<CardId>>>>,
    shared_types: OnceCell<Box<SharedTypeCounts>>,
    legendary_creature_counts: [OnceCell<i128>; 2],
    hand_card_counts: OnceCell<[usize; 2]>,
    sacrifice_prohibitions: [[OnceCell<bool>; 2]; 2],
    nonland_sacrifice_cost_prohibited: OnceCell<bool>,
    distinct_name_counts: RefCell<Vec<(Player, CountFilter, i128)>>,
    stat_counts: [RefCell<Vec<(CountFilter, i128)>>; 2],
    graveyard_card_type_masks: OnceCell<[u16; 2]>,
    cycling_cards_in_graveyard: [OnceCell<i128>; 2],
    controlled_auras_on_creatures: [OnceCell<i128>; 2],
    creature_counter_presence: RefCell<Vec<(CounterKind, bool)>>,
    controlled_counter_counts: RefCell<Vec<(Player, CounterKind, i128)>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<W: CharacteristicWorld + ?Sized> std::ops::Deref for CharacteristicQuery<'_, W> {
    type Target = Game;
    fn deref(&self) -> &Game {
        self.game
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Central current-name query. Views freeze this value for last-known information.
    pub(super) fn object_name(&self, id: CardId) -> &'static str {
        CharacteristicWorld::name(self, id)
    }
    pub(super) fn characteristic_query(&self) -> CharacteristicQuery<'_> {
        CharacteristicQuery::in_world(self)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'a, W: CharacteristicWorld + ?Sized> CharacteristicQuery<'a, W> {
    pub(super) fn world(&self) -> &'a W {
        self.world
    }

    pub(super) fn in_world(world: &'a W) -> Self {
        Self {
            world,
            game: world.game(),
            evaluation: ability_evaluation::evaluate_if_needed(world),
            mana_layers: OnceCell::new(),
            attackers: OnceCell::new(),
            source_terms: Default::default(),
            read_stat_sources: std::cell::Cell::new(false),
            stat_providers: OnceCell::new(),
            chosen_stat_sources: OnceCell::new(),
            read_keyword_sources: std::cell::Cell::new(false),
            contributor_providers: OnceCell::new(),
            live_stat_index: OnceCell::new(),
            recipient_grants: OnceCell::new(),
            attachment_index: OnceCell::new(),
            shared_types: OnceCell::new(),
            legendary_creature_counts: Default::default(),
            hand_card_counts: OnceCell::new(),
            sacrifice_prohibitions: Default::default(),
            nonland_sacrifice_cost_prohibited: OnceCell::new(),
            distinct_name_counts: Default::default(),
            stat_counts: Default::default(),
            graveyard_card_type_masks: Default::default(),
            cycling_cards_in_graveyard: Default::default(),
            controlled_auras_on_creatures: Default::default(),
            creature_counter_presence: Default::default(),
            controlled_counter_counts: Default::default(),
        }
    }

    pub(super) fn sacrifice_is_prohibited(&self, id: CardId) -> bool {
        let target = self.object(id);
        if target.zone != Zone::Battlefield {
            return true;
        }
        #[cfg(feature = "test-support")]
        if ability_world::TEST_SACRIFICE_PROHIBITED_OBJECT.get() == Some(self.reference(id)) {
            return true;
        }
        if self.keywords(id).contains(Keywords::CANT_BE_SACRIFICED) {
            return true;
        }
        let treasure = self.is_token(id)
            && self.kinds(id) & 16 != 0
            && self.subtypes(id).has(target.card, "Treasure");
        // Different recipient restrictions retain separate witnesses. Each
        // seat/cohort traverses the immutable provider world at most once.
        *self.sacrifice_prohibitions[target.controller.index()][usize::from(treasure)].get_or_init(
            || {
                let prohibits = |fragment: &StaticAbilityFragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::ControlledPermanentsCannotBeSacrificed
                    ) || treasure
                        && matches!(
                            fragment,
                            StaticAbilityFragment::ControlledTreasureTokensCannotBeSacrificed
                        )
                };
                (0..self.game.state.objects.len()).any(|index| {
                    ability_world::sacrifice_prohibition_provider_row();
                    let source = index as CardId;
                    let provider = self.object(source);
                    if provider.zone != Zone::Battlefield
                        || provider.controller != target.controller
                    {
                        return false;
                    }
                    #[cfg(feature = "test-support")]
                    if ability_world::TEST_SACRIFICE_PROHIBITOR.get()
                        == Some(self.reference(source))
                        && self.printed_abilities_available(source)
                    {
                        return true;
                    }
                    provider.card.static_fragments().any(prohibits)
                        && self.continuous_fragment_available(source, prohibits)
                })
            },
        )
    }

    pub(super) fn sacrifice_cost_is_prohibited(&self, id: CardId) -> bool {
        self.sacrifice_is_prohibited(id)
            || self.kinds(id) & 2 == 0
                && *self
                    .nonland_sacrifice_cost_prohibited
                    .get_or_init(|| life_loss::nonland_sacrifice_cost_prohibited(self))
    }

    /// The same borrowed world owns each entry choice and its copy origin.
    /// Exclude unrelated modes before walking any creature's bonuses. Keep
    /// the surviving choices in entry order for signed stat arithmetic.
    pub(super) fn chosen_stat_sources(&self) -> &[entry_choices::ChoiceRow] {
        let rows = self.chosen_stat_sources.get_or_init(|| {
            self.entry_values()
                .iter()
                .copied()
                .filter(|row| {
                    let source = self.object(row.object.card);
                    source.generation == row.object.generation
                        && (source.zone == Zone::Battlefield
                            || source.zone == Zone::Command && source.card.is_emblem())
                        && source.card.static_fragments().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ChosenModifier(_)
                                    | StaticAbilityFragment::EntryChosenPermanentBonus(_)
                            )
                        })
                        && self.ability_origin(row.object.card) == row.origin
                })
                .collect()
        });
        legality_work::rows(rows)
    }

    /// For a whole-board stat query, visit source and attachment modifiers
    /// only for their exact recipients. Preserve the original provider order
    /// for signed stats and capacity checks.
    pub(super) fn with_stat_provider_index(self) -> Self {
        self.index_stat_providers();
        self
    }

    fn index_stat_providers(&self) {
        self.stat_providers
            .get_or_init(|| self.build_stat_providers());
    }

    fn build_stat_providers(&self) -> Option<StatProviderIndex> {
        let sources = self.world.static_sources();
        if sources.len() < 2 {
            return None;
        }
        let mut index: Option<StatProviderIndex> = None;
        for (slot, &source) in legality_work::rows(sources).iter().enumerate() {
            use crate::cards::ScalingSubject;
            let object = self.world.object(source);
            let mut own = None;
            let mut attached = None;
            let mut fixed_bonus = false;
            let shared = object.card.static_fragments().any(|fragment| {
                if matches!(
                    fragment,
                    StaticAbilityFragment::ControlledFaceDownCreatureBonus(bonus) if can_sum_fixed(*bonus)
                ) || controlled_subtype_bonus(fragment).is_some()
                    || controlled_bonus(fragment).is_some()
                    || legendary_scale(fragment).is_some_and(|(stats, _)| can_sum_fixed(stats))
                {
                    fixed_bonus = true;
                    false
                } else if let StaticAbilityFragment::ScalingModifier(modifier) = fragment {
                    match modifier.subject {
                        ScalingSubject::Source => own = Some(self.world.reference(source)),
                        ScalingSubject::Attached
                        | ScalingSubject::AttachedCreature
                        | ScalingSubject::AttachedFromRecipient => attached = object.attached_to,
                    }
                    false
                } else {
                    supplies_additive_stats(fragment)
                }
            });
            // A shared modifier already visits both recipients. Never visit
            // a mixed source twice, even with multiple matching fragments.
            if shared || fixed_bonus && (own.is_some() || attached.is_some()) {
                if let Some(index) = &mut index {
                    index.shared.push((slot, source));
                }
                continue;
            }
            let index = index.get_or_insert_with(|| StatProviderIndex {
                shared: legality_work::rows(&sources[..slot])
                    .iter()
                    .copied()
                    .enumerate()
                    .collect(),
                ..StatProviderIndex::default()
            });
            // Evaluate this fixed anthem once per live printed group. A source
            // with another shared modifier still takes the ordinary loop above.
            if fixed_bonus
                && (object.zone == Zone::Battlefield
                    || object.zone == Zone::Command && object.card.is_emblem())
            {
                let reference = self.world.reference(source);
                for (i, group) in object.card.static_ability_groups().iter().enumerate() {
                    for fragment in group.fragments {
                        if let StaticAbilityFragment::ControlledFaceDownCreatureBonus(bonus) =
                            fragment
                            && (object.zone == Zone::Command
                                || self.continuous_group_available(reference, i, group))
                        {
                            let totals = index.face_down.get_or_insert_with(Default::default);
                            totals[object.controller.index()].add(slot, *bonus, None);
                        } else if let Some((bonus, other)) = controlled_bonus(fragment)
                            && (object.zone == Zone::Command
                                || self.continuous_group_available(reference, i, group))
                        {
                            let totals = index.controlled.get_or_insert_with(Default::default);
                            totals[object.controller.index()].add(
                                slot,
                                bonus,
                                other.then_some(reference),
                            );
                        } else if let Some((kind, bonus, other)) =
                            controlled_subtype_bonus(fragment)
                            && (object.zone == Zone::Command
                                || self.continuous_group_available(reference, i, group))
                        {
                            let totals = index
                                .controlled_subtypes
                                .get_or_insert_with(Default::default);
                            let group = totals[object.controller.index()].entry(kind).or_default();
                            group.add(slot, bonus, other.then_some(reference));
                        } else if let Some((stats, other)) = legendary_scale(fragment)
                            && (object.zone == Zone::Command
                                || self.continuous_group_available(reference, i, group))
                        {
                            let bonus =
                                self.legendary_bonus(reference, object.controller, stats, other);
                            let totals = index.legendary.get_or_insert_with(Default::default);
                            totals[object.controller.index()].add(slot, bonus, None);
                        }
                    }
                }
            }
            for recipient in own.into_iter().chain(attached.filter(|r| Some(*r) != own)) {
                index
                    .local_positions
                    .entry(linear::identity(Some(recipient)))
                    .push((slot, source));
            }
        }
        index
    }

    /// Crew, saddle and trigger cohorts read many objects from the same immutable world.
    pub(super) fn with_contributor_index(self) -> Self {
        let query = self.with_stat_provider_index();
        query.index_contributors();
        query
    }

    fn index_contributors(&self) -> &ContributorProviders {
        self.contributor_providers.get_or_init(|| {
            self.world
                .contributor_providers()
                .unwrap_or_else(|| ContributorProviders::new(self.world))
        })
    }

    fn stat_providers_for(&self, id: CardId) -> impl Iterator<Item = (usize, CardId)> + '_ {
        // Keep a single read cheap. Once a query visits a second recipient,
        // index even if the first equipped creature has yet to be visited.
        if self.stat_providers.get().is_none() && self.read_stat_sources.replace(true) {
            self.index_stat_providers();
        }
        let indexed = self.stat_providers.get().and_then(Option::as_ref);
        let mut direct = indexed
            .is_none()
            .then(|| self.world.static_sources().iter().copied().enumerate());
        let mut shared = indexed.map_or(&[][..], |index| index.shared.as_slice());
        let mut local = indexed
            .and_then(|index| {
                index
                    .local_positions
                    .get(linear::identity(Some(self.world.reference(id))))
            })
            .map_or(&[][..], |rows| legality_work::rows(rows));
        std::iter::from_fn(move || {
            if let Some(direct) = &mut direct {
                return direct.next();
            }
            if let Some((&row, rest)) = local.split_first()
                && shared.first().is_none_or(|next| row.0 < next.0)
            {
                local = rest;
                return Some(row);
            }
            let (&row, rest) = shared.split_first()?;
            shared = rest;
            Some(row)
        })
    }

    /// The same borrowed world owns both the grants and the intrinsic
    /// mana they supplement. A successor gets a fresh query of its own.
    pub(super) fn intrinsic_mana(&self, id: CardId) -> Option<usize> {
        self.world
            .intrinsic_mana_color_with_layers(id, self.evaluation.as_deref())
    }

    pub(super) fn mana_grants(&self, id: CardId) -> Vec<ability_order::GrantedManaAbility> {
        let providers = self.index_contributors();
        // Only removal and linked mana require timestamp order. Other grants
        // keep the menu's attachment and registry order, even if an unrelated
        // ability required a full layer evaluation for this query.
        let layers = self.mana_layers.get_or_init(|| {
            self.world.mana_needs_layers().then(|| {
                self.evaluation
                    .clone()
                    .unwrap_or_else(|| ability_evaluation::evaluate_abilities(self.world))
            })
        });
        // A standalone query has no visit cache for type providers. Share its
        // type census while emitting grants only for the requested recipient.
        let census = (layers.is_none()
            && providers.activations.has_creature_taps()
            && self.world.contributor_providers().is_none())
        .then(|| self.shared_creature_types().grants.as_slice());
        self.world
            .granted_mana_with_layers(id, layers.as_deref(), Some(providers), census)
    }
    pub(super) fn visit_shared_mana_recipes(
        &self,
        id: CardId,
        mut visit: impl FnMut(ManaProduction),
    ) {
        if let Some(evaluation) = &self.evaluation {
            for capabilities in evaluation.shared_borrowed_capabilities(self.world, id, true) {
                capabilities.mana_recipes().for_each(&mut visit);
            }
        }
    }
    /// Read granted activation templates from the shared layer result. Do
    /// not rebuild every object's layers for each prospective Treasure.
    pub(super) fn mana_templates(
        &self,
        id: CardId,
    ) -> impl Iterator<Item = (ability_order::GrantedAbilityKey, u16)> + '_ {
        self.evaluation
            .iter()
            .flat_map(move |e| e.result.objects[id as usize].grants.iter())
            .filter_map(|&grant| {
                let ability_order::GrantedAbilityKind::ActivatedTemplate(index) = grant.kind else {
                    return None;
                };
                grant
                    .granting_card
                    .granted_mana_template(Some(index))
                    .then_some((grant, index))
            })
    }

    /// Count actual surviving triggered instances through the ordered ability
    /// timeline, after provider suppression and recipient ability removal.
    pub(super) fn decayed_instances(&self, id: CardId) -> usize {
        if !self.on_battlefield(id) {
            return 0;
        }
        if let Some(evaluation) = &self.evaluation {
            evaluation.result.objects[id as usize].decayed_instances
        } else {
            // Ordinary keywords keep their mask-only fast path. Only an actual
            // Decayed attack needs multiplicity when there was no other reason
            // to evaluate the layer-six world.
            ability_evaluation::evaluate_abilities(self.world)
                .result
                .objects[id as usize]
                .decayed_instances
        }
    }
    pub(super) fn toxic_value(&self, id: CardId) -> u64 {
        if !self.on_battlefield(id) {
            return 0;
        }
        let visible_printed = self
            .evaluation
            .as_ref()
            .map(|evaluation| &evaluation.result.objects[id as usize]);
        let intrinsic = if self.world.face_down(id)
            || visible_printed.is_some_and(|row| !row.printed)
        {
            0
        } else {
            let recipe = self.world.recipe(id);
            u64::from(recipe.definition.printed_toxic()) + u64::from(recipe.exceptions.add_toxic)
        };
        intrinsic
            .checked_add(visible_printed.map_or(0, |row| row.granted_toxic))
            .capacity("toxic value exhausted")
    }
    pub(super) fn riot_instances(&self, id: CardId) -> usize {
        if let Some(evaluation) = &self.evaluation {
            evaluation.result.objects[id as usize].riot_instances
        } else {
            ability_evaluation::evaluate_abilities(self.world)
                .result
                .objects[id as usize]
                .riot_instances
        }
    }
    pub(super) fn object_ref(&self, id: CardId) -> ObjectRef {
        self.reference(id)
    }
    fn on_battlefield(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
    }
    fn current_kinds(&self, id: CardId) -> u16 {
        self.kinds(id)
    }
    fn is_creature(&self, id: CardId) -> bool {
        self.kinds(id) & 1 != 0
    }
    fn granted_subtypes(&self, id: CardId) -> GrantedSubtypes {
        self.subtypes(id)
    }
    fn stat_count(&self, filter: CountFilter, source: ObjectRef, owner: Player) -> i128 {
        if filter.zone == CountZone::Exile {
            return self.game.count_filter_in_world(self, filter, source, owner);
        }
        // Keyword-only queries may never build the stat provider index.
        // The filter includes the zone. Use the borrowed world's visit scope
        // as well, so separate queries in one menu can share the same walk.
        let counts = &self.stat_counts[owner.index()];
        // Share the inclusive count within this borrowed world. "Other"
        // removes only an exact source that contributes to that count.
        let inclusive = CountFilter {
            other: false,
            ..filter
        };
        let cached_count = {
            let cached = counts.borrow();
            legality_work::charge(cached.len());
            cached
                .iter()
                .find_map(|&(prior, count)| (prior == inclusive).then_some(count))
        };
        let count = cached_count.unwrap_or_else(|| {
            let count = self
                .game
                .count_filter_in_world(self.world, inclusive, source, owner);
            counts.borrow_mut().push((inclusive, count));
            count
        });
        count
            - i128::from(
                filter.other
                    && self
                        .game
                        .exact_source_matches_count(self.world, inclusive, source, owner),
            )
    }

    fn stat_value(&self, value: StatValue, source: ObjectRef, owner: Player) -> i128 {
        let evaluate = || self.game.stat_value_in_world(self, value, source, owner);
        let effective = |filter| {
            if self.world.reference(source.card) == source {
                self.object(source.card).text_changes.count_filter(filter)
            } else {
                filter
            }
        };
        match value {
            StatValue::ControlledAurasOnCreatures => {
                return *self.controlled_auras_on_creatures[owner.index()].get_or_init(evaluate);
            }
            StatValue::CyclingCardsInGraveyard => {
                return *self.cycling_cards_in_graveyard[owner.index()].get_or_init(evaluate);
            }
            StatValue::ControlledCreaturesWithCounter(kind)
            | StatValue::OtherControlledCreaturesWithCounter(kind) => {
                // Each seat and counter kind shares a single inclusive scan.
                // The borrowed world fixes both the effective types and the counters.
                let cached = {
                    let rows = self.controlled_counter_counts.borrow();
                    legality_work::rows(&rows)
                        .iter()
                        .find_map(|&(player, k, n)| (owner == player && k == kind).then_some(n))
                };
                let count = cached.unwrap_or_else(|| {
                    let n = self.game.stat_value_in_world(
                        self,
                        StatValue::ControlledCreaturesWithCounter(kind),
                        source,
                        owner,
                    );
                    self.controlled_counter_counts
                        .borrow_mut()
                        .push((owner, kind, n));
                    n
                });
                let id = source.card;
                return count
                    - i128::from(
                        matches!(value, StatValue::OtherControlledCreaturesWithCounter(_))
                            && self.world.reference(id) == source
                            && self.object(id).zone == Zone::Battlefield
                            && self.object(id).controller == owner
                            && self.is_creature(id)
                            && self.world.counter_count(id, kind) > 0,
                    );
            }
            StatValue::Count(filter) => return self.stat_count(effective(filter), source, owner),
            StatValue::CountUnion([first, second]) if first.zone != second.zone => {
                return self.stat_count(effective(*first), source, owner)
                    + self.stat_count(effective(*second), source, owner);
            }
            _ => {}
        }
        // With no source exclusion, all copies on a seat can use the same live name inventory.
        if let StatValue::DistinctNames(filter) = value
            && filter.zone == CountZone::Battlefield
            && !filter.other
        {
            let filter = effective(filter);
            let cached = {
                let counts = self.distinct_name_counts.borrow();
                legality_work::charge(counts.len());
                counts.iter().find_map(|&(player, prior, count)| {
                    (player == owner && prior == filter).then_some(count)
                })
            };
            return cached.unwrap_or_else(|| {
                let count = evaluate();
                self.distinct_name_counts
                    .borrow_mut()
                    .push((owner, filter, count));
                count
            });
        }
        if value == StatValue::LegendaryCreaturesYouControl {
            *self.legendary_creature_counts[owner.index()].get_or_init(evaluate)
        } else {
            evaluate()
        }
    }
    fn legendary_bonus(
        &self,
        source: ObjectRef,
        owner: Player,
        stats: Stats,
        other: bool,
    ) -> Stats {
        let count = self.stat_value(StatValue::LegendaryCreaturesYouControl, source, owner);
        let multiplier = (count - i128::from(other)).max(0);
        Stats {
            power: stats
                .power
                .checked_mul(multiplier)
                .capacity("power exhausted"),
            toughness: stats
                .toughness
                .checked_mul(multiplier)
                .capacity("toughness exhausted"),
        }
    }
    /// Only for static grants evaluated from the source and its controller.
    /// Cache leaves so different thresholds can share one count. Each exact
    /// source has only its fixed printed terms, independent of recipient count.
    fn source_stat_value(&self, value: StatValue, source: ObjectRef, controller: Player) -> i128 {
        let key = linear::identity(Some(source));
        linear::stat(value, |term| {
            if let StatValue::Fixed(n) = term {
                return i128::from(n);
            }
            // Direct player fields and absent histories cost less than a cache probe.
            let direct = match term {
                StatValue::ControllerSpeed
                | StatValue::HasEnduringStory
                | StatValue::HasCitysBlessing => true,
                StatValue::CreatureEntriesThisTurn { .. } => {
                    self.state.creature_entry_history.is_none()
                }
                StatValue::DungeonsCompleted(_) | StatValue::DistinctDungeonsCompleted => {
                    self.state.dungeons.is_none()
                }
                _ => false,
            };
            if direct {
                return self.stat_value(term, source, controller);
            }
            if let Some(terms) = self.source_terms.borrow().get(key) {
                legality_work::charge(terms.len());
                if let Some((_, n)) = terms.iter().find(|(prior, _)| *prior == term) {
                    return *n;
                }
            }
            // Evaluation can itself query characteristics. Hold no borrow across it.
            let n = self.stat_value(term, source, controller);
            self.source_terms.borrow_mut().entry(key).push((term, n));
            n
        })
    }
    fn stat_expression(&self, expr: StatExpr, source: ObjectRef, owner: Player) -> i128 {
        self.stat_value(expr.value, source, owner)
            .checked_mul(expr.multiplier)
            .and_then(|value| value.checked_add(expr.offset))
            .capacity("stat expression exhausted")
    }
    pub(super) fn creature_matches(
        &self,
        filter: CreatureFilter,
        controller: Player,
        source: ObjectRef,
        id: CardId,
    ) -> bool {
        self.creature_matches_any(std::slice::from_ref(&filter), controller, source, id)
    }
    pub(super) fn creature_matches_any(
        &self,
        filters: &[CreatureFilter],
        controller: Player,
        source: ObjectRef,
        id: CardId,
    ) -> bool {
        let object = self.object(id);
        if object.zone != Zone::Battlefield || filters.is_empty() {
            return false;
        }
        let kinds = self.current_kinds(id);
        if kinds & 1 == 0 {
            return false;
        }
        let token = CharacteristicWorld::is_token(self, id);
        let same = self.object_ref(id) == source;
        let subtypes = LazyCell::new(|| self.granted_subtypes(id));
        let attacking = LazyCell::new(|| CharacteristicWorld::attacking(self, id));
        filters.iter().any(|filter| {
            filter.matches_characteristics_with(
                object.card,
                token,
                kinds,
                || *subtypes,
                object.controller == controller,
                same,
                || *attacking,
            ) && (filter.keyword == Keywords::NONE || self.keywords(id).contains(filter.keyword))
        })
    }
    pub(super) fn controlled_creature_power_count(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        power: impl RangeBounds<i128>,
    ) -> usize {
        let mut count = 0;
        self.visit_controlled_creature_stats(player, exclude, &mut |stats| {
            count += usize::from(power.contains(&stats.power));
        });
        count
    }

    pub(super) fn distinct_controlled_creature_powers(&self, controller: Player) -> usize {
        let mut powers = Vec::new();
        self.visit_controlled_creature_stats(controller, None, &mut |stats| {
            powers.push(stats.power)
        });
        linear::order(&mut powers, |&p| (p as u128) ^ (1 << 127));
        powers.dedup();
        powers.len()
    }

    pub(super) fn stats(&self, id: CardId) -> Stats {
        self.layered_stats(id).1
    }
    pub(super) fn base_stats(&self, id: CardId) -> Stats {
        self.base_stats_if_present(id).unwrap_or_default()
    }
    fn base_stats_if_present(&self, id: CardId) -> Option<Stats> {
        let object = self.object(id);
        // CR 208.3: losing the creature type removes power and toughness.
        // A Vehicle card still has printed values outside the battlefield.
        if object.zone == Zone::Battlefield && !self.is_creature(id) {
            return None;
        }
        let recipe = self.recipe(id);
        let mut stats = if let Some((power, toughness)) = recipe.top().vehicle_stats() {
            Stats { power, toughness }
        } else {
            match recipe.top().effect() {
                Effect::Creature(power, toughness) => Stats {
                    power: i128::from(power),
                    toughness: i128::from(toughness),
                },
                _ => Stats::default(),
            }
        };
        if let Some(base) = recipe.copiable_base() {
            stats = base;
        }
        // Layer 7a applies in every zone, before setters and additive modifiers.
        if let Some(base) = object.card.dynamic_stats()
            && !recipe.lower_stat_cda_excluded
            && recipe.copiable_base().is_none()
            && self.continuous_fragment_available(id, |fragment| {
                matches!(fragment, StaticAbilityFragment::DynamicStats(..))
            })
        {
            let reference = self.object_ref(id);
            let power = base
                .power
                .map(|expr| self.stat_expression(expr, reference, object.controller));
            if let Some(power) = power {
                stats.power = power;
            }
            if let Some(expr) = base.toughness {
                stats.toughness = if let Some(p) = base.power
                    && p.value == expr.value
                    && p.multiplier == expr.multiplier
                {
                    power?
                        .checked_add(expr.offset)
                        .and_then(|v| v.checked_sub(p.offset))
                        .capacity("toughness exhausted")
                } else {
                    self.stat_expression(expr, reference, object.controller)
                };
            }
        }
        if object.zone == Zone::Battlefield {
            stats = self.apply_base_stat_layers(id, stats);
        }
        Some(stats)
    }
    pub(super) fn layered_stats(&self, id: CardId) -> (Stats, Stats) {
        // CR 107.2: use zero for missing values. Leave counters and modifiers
        // on the object in case it becomes a creature again.
        let Some(base) = self.base_stats_if_present(id) else {
            return (Stats::default(), Stats::default());
        };
        let object = self.object(id);
        let mut stats = base;
        let battlefield_creature = object.zone == Zone::Battlefield;
        if battlefield_creature
            || matches!(object.card.effect(), Effect::Creature(..))
            || object.card.vehicle_stats().is_some()
            || object.card.dynamic_stats().is_some()
        {
            let dynamic = object.card.dynamic_stats();
            let power_resource = if dynamic.is_some_and(|base| base.power.is_some()) {
                "power exhausted"
            } else if object.card.vehicle_stats().is_some() {
                "Vehicle power exhausted"
            } else {
                "power representation exhausted"
            };
            let toughness_resource = if dynamic.is_some_and(|base| base.toughness.is_some()) {
                "toughness exhausted"
            } else if object.card.vehicle_stats().is_some() {
                "Vehicle toughness exhausted"
            } else {
                "toughness representation exhausted"
            };
            // Only +1/+1 and -1/-1 counters cancel each other as a state-based action.
            // Other power/toughness counters remain distinct through layer 7c.
            let counters = self.counter_amounts(id);
            let symmetric = i128::from(counters.get(CounterKind::PlusOne))
                - i128::from(counters.get(CounterKind::MinusOne));
            let armor = i128::from(counters.get(CounterKind::PlusOnePlusTwo));
            let penalty = i128::from(counters.get(CounterKind::ZeroMinusOne))
                + 2 * i128::from(counters.get(CounterKind::ZeroMinusTwo));
            stats.power = stats
                .power
                .checked_add(object.growth.power)
                .and_then(|v| v.checked_add(symmetric + armor))
                .capacity(power_resource);
            stats.toughness = stats
                .toughness
                .checked_add(object.growth.toughness)
                .and_then(|v| v.checked_add(symmetric + 2 * armor - penalty))
                .capacity(toughness_resource);
        }
        if !battlefield_creature {
            return (base, stats);
        }
        stats += self.self_granted_artifact_bonus(id);
        if let Some(roles) = self.roles() {
            for effect in roles
                .until_next_turn_stats
                .iter()
                .filter(|effect| effect.recipient == self.reference(id))
            {
                stats += Stats {
                    power: effect.power,
                    toughness: effect.toughness,
                };
            }
        }
        stats += self.chosen_bonus(id);
        stats += self.live_static_bonus(id);
        if battlefield_creature
            && let Some(recipe) = self.stored_recipe(id)
            && recipe.exceptions.construct_bonuses != 0
            && self.printed_abilities_available(id)
        {
            let constructs = (0..self.game.state.objects.len())
                .map(|index| index as CardId)
                .filter(|&other| {
                    self.on_battlefield(other)
                        && self.object(other).controller == object.controller
                        && self
                            .subtypes(other)
                            .has(self.definition(other), "Construct")
                })
                .count();
            let bonus = constructs as i128 * i128::from(recipe.exceptions.construct_bonuses);
            stats += Stats {
                power: bonus,
                toughness: bonus,
            };
        }
        stats += self.attachment_bonus(id).0;
        // CR122.1j: this is a counter effect, independent of layer-six abilities.
        // A creature Equipment retains the bonus until the attachment SBA detaches it.
        for row in self.named_counter_rows() {
            let amount = row.count(CounterKind::Hone);
            if amount == 0 {
                continue;
            }
            let source = row.object();
            if self.reference(source.card) == source
                && self.is_equipment(source.card)
                && self.attachment_link(source, self.reference(id))
            {
                stats.power = stats
                    .power
                    .checked_add(i128::from(amount))
                    .capacity("hone power representation exhausted");
            }
        }
        // Only the small live-source index is traversed. Central zone transitions
        // maintain it, and snapshots own it; no derived stat cache needs invalidation.
        let mut recipient_colors = None;
        let face_down = LazyCell::new(|| self.world.face_down(id));
        let recipient_subtypes = LazyCell::new(|| self.granted_subtypes(id));
        let providers = self.stat_providers_for(id);
        let indexed = self.stat_providers.get().and_then(Option::as_ref);
        let mut start = 0;
        let mut apply_fixed = |end: usize, stats: &mut Stats| {
            if let Some(index) = indexed
                && start < end
            {
                let seat = object.controller.index();
                if let Some(bonuses) = &index.controlled {
                    *stats += bonuses[seat].between(start, end, self.reference(id));
                }
                if let Some(bonuses) = &index.legendary
                    && self.legendary(id)
                {
                    *stats += bonuses[seat].between(start, end, self.reference(id));
                }
                if let Some(bonuses) = &index.face_down
                    && *face_down
                {
                    *stats += bonuses[seat].between(start, end, self.reference(id));
                }
                if let Some(bonuses) = &index.controlled_subtypes
                    && !bonuses[seat].is_empty()
                {
                    let types = self.shared_creature_types().by_object[id as usize];
                    let recipient = self.reference(id);
                    legality_work::charge(bonuses[seat].len());
                    for (&kind, group) in &bonuses[seat] {
                        if types.contains_type(kind) {
                            *stats += group.between(start, end, recipient);
                        }
                    }
                }
            }
            start = end.saturating_add(1);
        };
        for (slot, source) in providers {
            apply_fixed(slot, &mut stats);
            #[cfg(feature = "test-support")]
            {
                let (sources, counts) = LAYERED_STAT_WORK.get();
                LAYERED_STAT_WORK.set((sources + 1, counts));
            }
            let object = self.object(source);
            if object.zone != Zone::Battlefield
                && !(object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            if object.card.static_ability_groups().iter().any(|group| {
                group
                    .fragments
                    .iter()
                    .any(|fragment| matches!(fragment, StaticAbilityFragment::DeathBaronLord))
            }) && ability_world::CharacteristicWorld::death_baron_applies(
                self,
                self.object_ref(source),
                id,
            ) && self.continuous_fragment_available(source, |fragment| {
                matches!(fragment, StaticAbilityFragment::DeathBaronLord)
            }) {
                stats += Stats {
                    power: 1,
                    toughness: 1,
                };
            }
            let reference = self.object_ref(source);
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                // The first recipient can still be using the unindexed registry.
                // Ignore other rules before consulting their entry choices.
                if !group.fragments.iter().any(supplies_additive_stats)
                    || object.zone == Zone::Battlefield
                        && !self.continuous_group_available(reference, index, group)
                {
                    continue;
                }
                for fragment in group.fragments {
                    if let StaticAbilityFragment::ScalingModifier(modifier) = *fragment {
                        use crate::cards::ScalingSubject;
                        let basis = match modifier.subject {
                            ScalingSubject::Source => (source == id).then_some(source),
                            ScalingSubject::AttachedCreature if !self.is_creature(id) => None,
                            ScalingSubject::Attached
                            | ScalingSubject::AttachedCreature
                            | ScalingSubject::AttachedFromRecipient => {
                                self.attached(reference, id).then_some(
                                    if modifier.subject == ScalingSubject::AttachedFromRecipient {
                                        id
                                    } else {
                                        source
                                    },
                                )
                            }
                        };
                        if let Some(basis) = basis {
                            let value = self.stat_value(
                                modifier.value,
                                self.reference(basis),
                                self.object(basis).controller,
                            );
                            stats += Stats {
                                power: modifier
                                    .stats
                                    .power
                                    .checked_mul(value)
                                    .capacity("power exhausted"),
                                toughness: modifier
                                    .stats
                                    .toughness
                                    .checked_mul(value)
                                    .capacity("toughness exhausted"),
                            };
                        }
                        continue;
                    }
                    let controlled_bonus = match *fragment {
                        StaticAbilityFragment::ControlledAttackersWithoutSubtype {
                            subtype,
                            stats,
                            ..
                        } if self.controlled_attacker_without_subtype(reference, id, subtype) => {
                            Some(stats)
                        }
                        StaticAbilityFragment::ControlledCreaturesWithCounterBonus {
                            kind,
                            stats,
                        } if self.counter_amounts(id).get(kind) != 0 => Some(stats),
                        StaticAbilityFragment::ControlledFaceDownCreatureBonus(bonus)
                            if *face_down =>
                        {
                            Some(bonus)
                        }
                        StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus {
                            maximum,
                            stats,
                        } if self.world.mana_value(id) <= maximum => Some(stats),
                        StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
                            other,
                            stats,
                        } if (!other || source != id)
                            && object.controller == self.object(id).controller
                            && recipient_colors
                                .get_or_insert_with(|| self.world.colors(id))
                                .count_ones()
                                >= 2 =>
                        {
                            Some(stats)
                        }
                        StaticAbilityFragment::OtherControlledColorlessCreatureBonus(stats)
                            if source != id
                                && object.controller == self.object(id).controller
                                && *recipient_colors
                                    .get_or_insert_with(|| self.world.colors(id))
                                    == 0 =>
                        {
                            Some(stats)
                        }
                        _ => None,
                    };
                    if let Some(bonus) = controlled_bonus
                        && object.controller == self.object(id).controller
                    {
                        stats += bonus;
                    }
                    // The first unindexed read still needs only one layer-four lookup.
                    if let Some((kind, bonus, other)) = controlled_subtype_bonus(fragment) {
                        let recipient = self.object(id);
                        if (!other || source != id)
                            && object.controller == recipient.controller
                            && recipient_subtypes.has(recipient.card, kind.name())
                        {
                            stats += bonus;
                        }
                        continue;
                    }
                    let group_bonus = match *fragment {
                        StaticAbilityFragment::CreatureGroupTapStateBonus {
                            filters,
                            tapped,
                            untapped,
                        } => Some((
                            filters,
                            if self.object(id).tapped {
                                tapped
                            } else {
                                untapped
                            },
                        )),
                        StaticAbilityFragment::CreatureGroupBonus { filters, stats }
                        | StaticAbilityFragment::CreatureGroupScaling { filters, stats, .. }
                        | StaticAbilityFragment::CreatureGroupRecipientScaling {
                            filters,
                            stats,
                            ..
                        } => Some((filters, stats)),
                        _ => None,
                    };
                    if let Some((filters, bonus)) = group_bonus
                        && self.creature_matches_any(filters, object.controller, reference, id)
                    {
                        // One application even if several filters match. Share only values
                        // that the provider supplies to every matching creature.
                        let value = match *fragment {
                            StaticAbilityFragment::CreatureGroupScaling { value, .. } => {
                                self.source_stat_value(value, reference, object.controller)
                            }
                            StaticAbilityFragment::CreatureGroupRecipientScaling {
                                value, ..
                            } => self.stat_value(value, self.object_ref(id), object.controller),
                            _ => 1,
                        };
                        stats += Stats {
                            power: bonus
                                .power
                                .checked_mul(value)
                                .capacity("scaled group power exhausted"),
                            toughness: bonus
                                .toughness
                                .checked_mul(value)
                                .capacity("scaled group toughness exhausted"),
                        };
                    }
                    if let StaticAbilityFragment::ControlledCreatureBonusPerSubtype {
                        exclude,
                        maximum,
                    } = *fragment
                        && object.controller == self.object(id).controller
                    {
                        let subtypes = self.granted_subtypes(id);
                        let card = self.definition(id);
                        if !subtypes.has(card, exclude) {
                            let amount = subtypes
                                .creature_type_set(card)
                                .count()
                                .min(u32::from(maximum));
                            let amount = i128::from(amount);
                            stats += Stats {
                                power: amount,
                                toughness: amount,
                            };
                        }
                    }
                    if matches!(
                        fragment,
                        StaticAbilityFragment::NontokenCreatureBonusPerSameName
                    ) && !self.object(id).is_token()
                        && object.controller == self.object(id).controller
                    {
                        let name = self.world.name(id);
                        if !name.is_empty() {
                            let count = (0..self.state.objects.len())
                                .map(|i| i as CardId)
                                .filter(|&other| {
                                    other != id
                                        && self.object(other).zone == Zone::Battlefield
                                        && self.object(other).controller == object.controller
                                        && self.current_kinds(other) & 1 != 0
                                        && crate::card_names::same_name(
                                            name,
                                            self.world.name(other),
                                        )
                                })
                                .count() as i128;
                            stats += Stats {
                                power: count,
                                toughness: count,
                            };
                        }
                    }
                    if let Some((bonus, other)) = legendary_scale(fragment) {
                        if object.controller == self.object(id).controller && self.legendary(id) {
                            stats +=
                                self.legendary_bonus(reference, object.controller, bonus, other);
                        }
                        continue;
                    }
                    let legendary_bonus = match *fragment {
                        StaticAbilityFragment::ControlledLegendaryCreatureBonus(bonus)
                        | StaticAbilityFragment::OtherControlledLegendaryCreatureBonus(bonus) => {
                            Some((bonus, None))
                        }
                        StaticAbilityFragment::ControlledLegendaryCreatureScaling {
                            value,
                            stats,
                        } => Some((stats, Some(value))),
                        _ => None,
                    };
                    if let Some((bonus, value)) = legendary_bonus
                        && (source != id
                            || !matches!(
                                fragment,
                                StaticAbilityFragment::OtherControlledLegendaryCreatureBonus(_)
                            ))
                        && object.controller == self.object(id).controller
                        && self.legendary(id)
                    {
                        let value = value.map_or(1, |value| {
                            self.source_stat_value(value, reference, object.controller)
                        });
                        stats += Stats {
                            power: bonus.power.checked_mul(value).capacity("power exhausted"),
                            toughness: bonus
                                .toughness
                                .checked_mul(value)
                                .capacity("toughness exhausted"),
                        };
                    }
                }
            }
        }
        apply_fixed(usize::MAX, &mut stats);
        // CR 613.4e: switches apply after all stat setters, boosts and counters.
        if self
            .roles()
            .and_then(|roles| roles.power_toughness_switches.as_ref())
            .and_then(|switches| switches.get(id as usize))
            .copied()
            .flatten()
            .is_some_and(|object| object == self.reference(id))
        {
            std::mem::swap(&mut stats.power, &mut stats.toughness);
        }
        (base, stats)
    }
    fn attachment_sources_for<'b>(
        &'b self,
        contributors: Option<&'b ContributorProviders>,
        id: CardId,
    ) -> &'b [CardId] {
        if !self.world.has_attachment_sources() {
            return &[];
        }
        let target = self.reference(id);
        if let Some(providers) = contributors {
            return providers.attachments_for(target);
        }
        self.attachment_index
            .get_or_init(|| Box::new(ContributorProviders::attachment_index(self.world)))
            .get(linear::identity(Some(target)))
            .map_or(&[], |sources| legality_work::rows(sources))
    }

    fn shared_creature_types(&self) -> &SharedTypeCounts {
        self.shared_types.get_or_init(|| {
            // The immutable underlying world owns the same layer-four facts.
            // Share its attachment and subtype indexes for the whole census.
            ability_evaluation::during_visit(self.world, || {
                let mut groups = Box::new(SharedTypeCounts {
                    by_object: legality_work::table(
                        Default::default(),
                        self.game.state.objects.len(),
                    ),
                    grants: legality_work::table(Default::default(), self.game.state.objects.len()),
                    ..Default::default()
                });
                for (id, types) in groups.by_object.iter_mut().enumerate() {
                    let id = id as CardId;
                    let object = self.world.object(id);
                    if object.zone == Zone::Battlefield && self.world.kinds(id) & 1 != 0 {
                        let grants = self.world.subtypes(id);
                        groups.grants[id as usize] = Some(grants);
                        *types = grants.creature_type_set(self.world.definition(id));
                        if !types.is_empty() {
                            groups.population.entry(*types).or_default()
                                [object.controller.index()] += 1;
                        }
                    }
                }
                groups
            })
        })
    }

    fn shared_creature_type_bonus(&self, recipient: CardId, controller: Player) -> i128 {
        let index = self.shared_creature_types();
        let types = index.by_object[recipient as usize];
        if types.is_empty() {
            return 0;
        }
        let mut cache = index.totals.borrow_mut();
        let counts = cache.entry(types).or_insert_with(|| {
            let mut result = [0; 2];
            legality_work::charge(index.population.len());
            for (&other, counts) in &index.population {
                if types.intersects(other) {
                    result[0] += counts[0];
                    result[1] += counts[1];
                }
            }
            result
        });
        let included = self.object(recipient).controller == controller;
        (counts[controller.index()] - usize::from(included)) as i128
    }

    pub(super) fn stat_grants(
        &self,
        recipient: ObjectRef,
        equipment: bool,
    ) -> impl Iterator<Item = &self_granted::Row> {
        let index = self
            .recipient_grants
            .get_or_init(|| ability_evaluation::recipient_grants(self.world));
        ability_evaluation::stat_grants(self.game, index.clone(), recipient, equipment)
    }

    pub(super) fn attachment_bonus(&self, id: CardId) -> (Stats, Keywords) {
        self.attachment_effects(id, true)
    }

    fn attachment_effects(&self, id: CardId, include_stats: bool) -> (Stats, Keywords) {
        let mut keywords = Keywords::NONE;
        if !self.on_battlefield(id) {
            return (Stats::default(), keywords);
        }
        let mut stats = Stats::default();
        let evaluation = self.evaluation.as_ref();
        if include_stats {
            stats = self.self_granted_equipment_bonus(id);
            if let Some(evaluation) = evaluation {
                stats += evaluation.equipped_creature_bonus(id);
            }
        }
        let contributors = self.contributor_providers();
        let sources = self.attachment_sources_for(contributors.as_deref(), id);
        #[cfg(feature = "test-support")]
        ATTACHMENT_EFFECT_ROWS.set(ATTACHMENT_EFFECT_ROWS.get().saturating_add(sources.len()));
        for &source in sources {
            let object = self.object(source);
            if object.zone != Zone::Battlefield {
                continue;
            }
            if CharacteristicWorld::attached(self, self.object_ref(source), id) {
                for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                    if evaluation.is_some_and(|evaluation| {
                        !evaluation.group_available(self.object_ref(source), index)
                    }) {
                        continue;
                    }
                    for fragment in group.fragments {
                        match *fragment {
                            StaticAbilityFragment::AttachmentStats(value) if include_stats => {
                                stats += value
                            }
                            StaticAbilityFragment::AttachmentBonusForSharedCreatureTypes
                                if include_stats =>
                            {
                                let bonus = self.shared_creature_type_bonus(id, object.controller);
                                stats += Stats {
                                    power: bonus,
                                    toughness: bonus,
                                };
                            }
                            StaticAbilityFragment::AttachmentConditionalBonus {
                                condition,
                                bonus,
                            } if self.stat_value(
                                condition,
                                self.reference(source),
                                object.controller,
                            ) != 0 =>
                            {
                                if include_stats {
                                    stats += bonus.stats;
                                }
                                keywords =
                                    keywords.union(object.text_changes.keywords(bonus.keywords));
                            }
                            StaticAbilityFragment::AttachmentKeywords(value) => {
                                keywords = keywords.union(object.text_changes.keywords(value))
                            }
                            _ => (),
                        }
                    }
                }
            }
        }
        (stats, keywords)
    }
    /// Resolve indexed leaves and share source-independent totals across copies.
    /// Leave unsupported conditions to the bounded attacker check.
    fn possible_haste_condition(
        &self,
        source: CardId,
        condition: StatValue,
        totals: &RefCell<Vec<(Player, StatValue, i128)>>,
    ) -> bool {
        // Shared totals are keyed by the printed expression. Keep modified
        // sources for the full test using their own effective conditions.
        if !self.object(source).text_changes.is_empty() {
            return true;
        }
        let owner = self.object(source).controller;
        let reference = self.reference(source);
        let unknown = std::cell::Cell::new(false);
        let shared = |term| {
            let cached = totals.borrow();
            if let Some(n) = legality_work::rows(&cached)
                .iter()
                .find_map(|&(player, prior, n)| (player == owner && prior == term).then_some(n))
            {
                return n;
            }
            if cached.len() == combat_menu::CLASSES {
                unknown.set(true);
                return 0;
            }
            drop(cached);
            let n = self.stat_value(term, reference, owner);
            totals.borrow_mut().push((owner, term, n));
            n
        };
        let value = linear::stat(condition, |term| match term {
            StatValue::Fixed(_)
            | StatValue::ControllerTurn
            | StatValue::ControllerSpeed
            | StatValue::ControllerHandSize
            | StatValue::HasEnduringStory
            | StatValue::OpponentLifeAtMost(_)
            | StatValue::OpponentNoncombatDamageThisTurn
            | StatValue::SourceDashed
            | StatValue::SourceBlitzed
            | StatValue::SourceWasCast
            | StatValue::SourceColorCountMatches(_)
            | StatValue::SourceClassLevelAtLeast(_)
            | StatValue::SourceEnteredThisTurn => self.stat_value(term, reference, owner),
            StatValue::SourceEquipmentCount | StatValue::OtherControlledColorlessCreatures => {
                self.world.value(term, source)
            }
            StatValue::Count(filter) => {
                let inclusive = CountFilter {
                    other: false,
                    ..filter
                };
                shared(StatValue::Count(inclusive))
                    - i128::from(
                        filter.other
                            && self
                                .game
                                .exact_source_matches_count(self, inclusive, reference, owner),
                    )
            }
            StatValue::HasColor {
                filter: CountFilter { other: false, .. },
                ..
            }
            | StatValue::OwnExiledAdventurerCard
            | StatValue::MulticoloredPermanentsYouControl => shared(term),
            _ => {
                unknown.set(true);
                0
            }
        });
        unknown.get() || value != 0
    }

    /// Pool identical haste filters, keeping the exclusion for "other" until
    /// a second source supplies the same grant. Only test indexed source
    /// conditions here. Each survivor still needs the full check. Exceptional
    /// grants or more than one menu's worth of filters keep all candidates.
    fn attack_haste_sources(&self) -> AttackHaste {
        use StaticAbilityFragment as F;
        let mut haste = AttackHaste::default();
        let totals = RefCell::new(Vec::new());
        if let Some(roles) = self.roles() {
            for &(i, slot) in legality_work::rows(&self.live_stat_index().keywords) {
                let row = &roles.live_static[i];
                let effect = &row.effects[slot];
                if !effect.keywords.contains(Keywords::HASTE) {
                    continue;
                }
                let ours = self.object(row.source.card).controller == self.state.active;
                match effect.recipients {
                    LiveStatRecipients::EquippedCreaturesYouControl => haste.equipped |= ours,
                    LiveStatRecipients::ModifiedCreaturesYouControl => haste.modified |= ours,
                    _ => {
                        haste.possible_for_all = true;
                        return haste;
                    }
                }
            }
        }
        for &source in legality_work::rows(&self.index_contributors().keywords) {
            let controller = self.object(source).controller;
            let ours = controller == self.state.active;
            for fragment in self.recipe(source).definition.static_fragments() {
                if battlefield_keywords(fragment).is_none_or(|mask| !mask.contains(Keywords::HASTE))
                {
                    continue;
                }
                let grant = match *fragment {
                    F::ControlledMulticoloredCreatureKeywords(_) => {
                        if ours {
                            haste.multicolored = Some(self.reference(source));
                        }
                        continue;
                    }
                    F::ConditionalEquippedCreatureKeywords { condition, .. } => {
                        haste.equipped |=
                            ours && self.possible_haste_condition(source, condition, &totals);
                        continue;
                    }
                    F::ControlledEquippedCreatureKeywords(_)
                    | F::ControlledEquippedSubtypeKeywords { .. } => {
                        haste.equipped |= ours;
                        continue;
                    }
                    F::CounterKeywords(filter) | F::CounterRule(filter) => {
                        // Repeated +1/+1 grants already use the ordered layer.
                        if ours
                            && haste
                                .counter
                                .replace((self.reference(source), filter))
                                .is_some()
                        {
                            haste.possible_for_all = true;
                            return haste;
                        }
                        continue;
                    }
                    F::KeywordGrant(grant) | F::StaticRuleGrant(grant) => grant,
                    _ => {
                        haste.possible_for_all = true;
                        return haste;
                    }
                };
                if grant.own_turn && !ours
                    || grant.condition.is_some_and(|condition| {
                        !self.possible_haste_condition(source, condition, &totals)
                    })
                {
                    continue;
                }
                if grant.source_only() {
                    haste.source_only.insert(source);
                    continue;
                }
                if let Some(slot) =
                    legality_work::rows(&haste.shared)
                        .iter()
                        .position(|(saved, player, _)| {
                            *player == controller && saved.recipients == grant.recipients
                        })
                {
                    let single = &mut haste.shared[slot].2;
                    if *single != Some(source) {
                        *single = None;
                    }
                } else if haste.shared.len() == combat_menu::CLASSES {
                    haste.possible_for_all = true;
                    return haste;
                } else {
                    haste.shared.push((grant, controller, Some(source)));
                }
            }
        }
        haste
    }

    /// For a battlefield recipient, inspect only its own attachment edges.
    pub(super) fn indexed_attack_modification(&self, id: CardId) -> bool {
        let target = self.reference(id);
        self.counter_amounts(id).has_any()
            || self
                .attachment_status_from(target, self.index_contributors().attachments_for(target))
                .1
    }

    /// The contributor index gives this recipient's attachments only. Inspect
    /// each edge a bounded number of times even with many copies of a lord.
    fn possible_attached_haste(&self, haste: &AttackHaste, id: CardId) -> bool {
        use StaticAbilityFragment as F;
        let target = self.reference(id);
        let attachments = self.index_contributors().attachments_for(target);
        if attachments.is_empty() {
            return false;
        }
        haste.equipped && self.equipped(id)
            || attachments.iter().any(|&source| {
                self.object(source)
                    .card
                    .static_fragments()
                    .any(|fragment| match *fragment {
                        F::AttachmentKeywords(mask) => mask.contains(Keywords::HASTE),
                        F::AttachmentConditionalBonus { bonus, .. } => {
                            bonus.keywords.contains(Keywords::HASTE)
                        }
                        _ => false,
                    })
            })
    }

    /// Return whether defender is certain and haste is possible.
    /// Ordered layer six has exact masks. Otherwise grants can only add
    /// keywords. Resolve types once per recipient across haste filters.
    pub(super) fn attack_keyword_bounds(&self) -> impl Fn(CardId) -> (bool, bool) + '_ {
        use StaticAbilityFragment as F;
        let haste = LazyCell::new(move || self.attack_haste_sources());
        move |id| {
            if let Some(layer) = &self.evaluation {
                let keywords = layer.result.objects[id as usize].keywords;
                return (
                    keywords.contains(Keywords::DEFENDER),
                    keywords.contains(Keywords::HASTE),
                );
            }
            let object = self.object(id);
            let recipe = self.recipe(id);
            // Intrinsic keywords include the exact permanent's delve receipt.
            let present = CharacteristicWorld::intrinsic_keywords(self, id)
                .union(self.copied_keywords(id))
                .union(object.gained_keywords);
            let has_haste_fragment = |fragment: &StaticAbilityFragment| match *fragment {
                F::SourceCounterCreature {
                    keywords,
                    kind,
                    minimum,
                    ..
                }
                | F::SourceCounterSubtype {
                    keywords,
                    kind,
                    minimum,
                    ..
                } => keywords.contains(Keywords::HASTE) && self.counter_count(id, kind) >= minimum,
                F::SourceAdditionalCreature { keywords, .. }
                | F::SourcePlusOnePlacedKeywords(keywords) => keywords.contains(Keywords::HASTE),
                _ => false,
            };
            let possible_haste = !object.summoning_sick
                || present.contains(Keywords::HASTE)
                || haste.possible_for_all
                || haste.source_only.contains(id)
                || haste
                    .multicolored
                    .is_some_and(|source| self.controlled_multicolored_creature(source, id))
                || haste.counter.is_some_and(|(source, filter)| {
                    ability_evaluation::counter_keywords(self, source, id, filter).is_some()
                })
                || haste.modified && self.indexed_attack_modification(id)
                || self.possible_attached_haste(&haste, id)
                || recipe.definition.static_fragments().any(has_haste_fragment)
                || object.card.static_fragments().any(has_haste_fragment)
                || {
                    let kinds = LazyCell::new(|| self.current_kinds(id));
                    let subtypes = LazyCell::new(|| self.granted_subtypes(id));
                    let attacking = LazyCell::new(|| CharacteristicWorld::attacking(self, id));
                    legality_work::rows(&haste.shared)
                        .iter()
                        .any(|&(grant, controller, single)| {
                            grant.matches_characteristics_with(
                                object.card,
                                object.is_token(),
                                *kinds,
                                || *subtypes,
                                object.controller == controller,
                                single == Some(id),
                                || *attacking,
                                controller == self.state.active,
                            )
                        })
                };
            (present.contains(Keywords::DEFENDER), possible_haste)
        }
    }

    pub(super) fn keywords(&self, id: CardId) -> Keywords {
        let keywords = self.base_keywords(id);
        let target = self.object(id);
        if target.zone != Zone::Stack {
            return keywords;
        }
        let definition = self.effective_spell_card(id);
        self.stack_spell_keywords(
            target.controller,
            definition,
            keywords,
            self.kinds(id) & (4 | 8) != 0,
            || self.world.colors(id),
            |subtype| CharacteristicWorld::subtypes(self, id).has(definition, subtype),
        )
    }
    pub(super) fn proposed_spell_keywords(
        &self,
        controller: Player,
        definition: Card,
        subtypes: GrantedSubtypes,
    ) -> Keywords {
        self.stack_spell_keywords(
            controller,
            definition,
            definition.keywords(),
            definition.kind_mask() & (4 | 8) != 0,
            || definition.colors(),
            |subtype| subtypes.has(definition, subtype),
        )
    }
    fn stack_spell_keywords(
        &self,
        controller: Player,
        definition: Card,
        mut keywords: Keywords,
        instant_or_sorcery: bool,
        colors: impl FnOnce() -> u8,
        has_subtype: impl Fn(&str) -> bool,
    ) -> Keywords {
        // The ability that grants this spell flash functions on the stack (CR 113.6e).
        if let Some(
            condition @ (crate::cards::SelfCastTiming::FlashAfterCrime
            | crate::cards::SelfCastTiming::FlashWithGraveyardManaValues(_)
            | crate::cards::SelfCastTiming::FlashWhileControlKeyword(_)
            | crate::cards::SelfCastTiming::FlashWhileControlSubtype(_)),
        ) = definition.self_cast_timing()
            && super::cast_timing::self_cast_timing_applies(self.world, controller, condition)
        {
            keywords = keywords.union(Keywords::FLASH);
        }
        if !instant_or_sorcery {
            return keywords;
        }
        let spell_colors = std::cell::LazyCell::new(colors);
        for &source in self.static_sources() {
            let object = self.object(source);
            if object.zone != Zone::Battlefield || object.controller != controller {
                continue;
            }
            for fragment in object.card.static_fragments() {
                let grant = match *fragment {
                    StaticAbilityFragment::ControlledInstantSorcerySplitSecond => {
                        Keywords::SPLIT_SECOND
                    }
                    StaticAbilityFragment::ControlledInstantSorceryKeywords(grant) => grant,
                    StaticAbilityFragment::ControlledInstantSorceryColorKeywords {
                        colors,
                        keywords: grant,
                    } if *spell_colors & object.text_changes.colors(colors) != 0 => grant,
                    StaticAbilityFragment::ControlledInstantSorcerySubtypeKeywords {
                        subtype,
                        keywords: grant,
                    } if has_subtype(subtype) => grant,
                    _ => continue,
                };
                if !keywords.contains(grant)
                    && self.continuous_fragment_available(source, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    })
                {
                    keywords = keywords.union(grant);
                }
            }
        }
        keywords
    }
    fn base_keywords(&self, id: CardId) -> Keywords {
        if (matches!(self.object(id).zone, Zone::Battlefield | Zone::Stack)
            || self
                .counter_amounts(id)
                .keyword_amounts()
                .iter()
                .any(|n| *n > 0))
            && let Some(evaluation) = self.evaluation.as_ref()
        {
            return evaluation.result.objects[id as usize].keywords;
        }
        if self.object(id).zone == Zone::Stack {
            let definition = self.effective_spell_card(id);
            if definition.inset_parent().is_some() {
                return definition.info().keywords;
            }
        }
        let target = self.object(id);
        let mut keywords = CharacteristicWorld::intrinsic_keywords(self, id)
            .union(target.gained_keywords)
            .union(CharacteristicWorld::copied_keywords(self, id))
            .union(self.attachment_effects(id, false).1)
            .union(CharacteristicWorld::counter_subtype_keywords(self, id))
            .union(CharacteristicWorld::additional_creature_keywords(self, id))
            .union(CharacteristicWorld::placement_history_keywords(self, id));
        if target.zone != Zone::Battlefield {
            return keywords;
        }
        if self.is_suspected(id) {
            keywords = keywords.union(Keywords::MENACE).union(Keywords::CANT_BLOCK);
        }
        let reference = self.object_ref(id);
        let target_kinds = LazyCell::new(|| self.current_kinds(id));
        let attacking = LazyCell::new(|| CharacteristicWorld::attacking(self, id));
        let subtypes = LazyCell::new(|| self.granted_subtypes(id));
        // A standalone query can visit the whole battlefield outside a menu.
        // Never rescan stat-only providers for each recipient's keywords.
        if self.read_keyword_sources.replace(true) {
            self.index_contributors();
        }
        let contributors = self.contributor_providers();
        let sources = contributors.as_deref().map_or_else(
            || std::borrow::Cow::Owned(CharacteristicWorld::static_source_candidates(self)),
            |index| {
                #[cfg(feature = "test-support")]
                CONTRIBUTOR_KEYWORD_ROWS.set(CONTRIBUTOR_KEYWORD_ROWS.get() + index.keywords.len());
                std::borrow::Cow::Borrowed(legality_work::rows(&index.keywords))
            },
        );
        for &source in sources.iter() {
            let object = self.object(source);
            if object.zone != Zone::Battlefield
                && !(object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            for group in CharacteristicWorld::recipe(self, source)
                .definition
                .static_ability_groups()
            {
                if !entry_modes::group_enabled(self, self.object_ref(source), group) {
                    continue;
                }
                for fragment in group.fragments {
                    match *fragment {
                        StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
                            kinds,
                            keywords: grant,
                            ..
                        } if self.world.own_turn_source_or_controlled_creature_kind(
                            self.object_ref(source),
                            id,
                            kinds,
                        ) =>
                        {
                            keywords = keywords.union(grant);
                        }
                        StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
                            other,
                            keywords: grant,
                            ..
                        } if self.world.controlled_transformed_matches(
                            self.object_ref(source),
                            id,
                            other,
                        ) =>
                        {
                            keywords = keywords.union(grant);
                        }
                        StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
                        | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                        | StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. } => {
                            if let Some(grant) = ability_evaluation::controlled_subtype_keywords(
                                self,
                                *fragment,
                                self.object_ref(source),
                                id,
                            ) {
                                keywords = keywords.union(grant);
                            }
                        }
                        StaticAbilityFragment::GrantRiotToOtherControlledSubtype(subtype)
                            if target.controller == object.controller
                                && id != source
                                && subtypes
                                    .has(CharacteristicWorld::definition(self, id), subtype) =>
                        {
                            keywords = keywords.union(Keywords::RIOT)
                        }
                        StaticAbilityFragment::ConditionalEquippedCreatureKeywords {
                            condition,
                            keywords: grant,
                        } if target.controller == object.controller
                            && *target_kinds & 1 != 0
                            && self.equipped(id)
                            && self.world.value(condition, source) != 0 =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::ControlledEquippedCreatureKeywords(grant)
                            if target.controller == object.controller
                                && *target_kinds & 1 != 0
                                && self.equipped(id) =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::ControlledTappedKeywords {
                            other,
                            keywords: grant,
                        }
                        | StaticAbilityFragment::ControlledUntappedCreatureKeywords {
                            other,
                            keywords: grant,
                        } if target.controller == object.controller
                            && target.tapped
                                == matches!(
                                    fragment,
                                    StaticAbilityFragment::ControlledTappedKeywords { .. }
                                )
                            && *target_kinds & 1 != 0
                            && (!other || id != source) =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(grant)
                            if self.world.other_controlled_legendary_creature(
                                self.object_ref(source),
                                id,
                            ) =>
                        {
                            keywords = keywords.union(grant);
                        }
                        StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(grant)
                            if self
                                .world
                                .controlled_multicolored_creature(self.object_ref(source), id) =>
                        {
                            keywords = keywords.union(grant);
                        }
                        StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords {
                            condition,
                            keywords: grant,
                        } if self.world.other_tapped_legendary_creature_applies(
                            self.object_ref(source),
                            id,
                            condition,
                        ) =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::ControlledUntappedSubtypeKeywords {
                            subtype,
                            keywords: grant,
                        } if !target.tapped
                            && target.controller == object.controller
                            && subtypes.has(CharacteristicWorld::definition(self, id), subtype) =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::PlusOnePlacedKeywords {
                            filter,
                            keywords: grant,
                        } if CharacteristicWorld::placement_history_recipient(
                            self,
                            self.object_ref(source),
                            filter,
                            id,
                        ) =>
                        {
                            keywords = keywords.union(grant)
                        }
                        StaticAbilityFragment::DeathBaronLord
                            if ability_world::CharacteristicWorld::death_baron_applies(
                                self,
                                self.object_ref(source),
                                id,
                            ) =>
                        {
                            keywords = keywords.union(Keywords::DEATHTOUCH)
                        }
                        StaticAbilityFragment::KeywordGrant(grant)
                        | StaticAbilityFragment::StaticRuleGrant(grant) => {
                            let provider = self.object_ref(source);
                            if (!grant.source_only() || reference == provider)
                                && grant.condition.is_none_or(|value| {
                                    self.source_stat_value(value, provider, object.controller) != 0
                                })
                                && grant.matches_characteristics_with(
                                    target.card,
                                    target.is_token(),
                                    *target_kinds,
                                    || *subtypes,
                                    target.controller == object.controller,
                                    reference == provider,
                                    || *attacking,
                                    object.controller == self.state.active,
                                )
                            {
                                keywords =
                                    keywords.union(object.text_changes.keywords(grant.keywords));
                            }
                        }
                        StaticAbilityFragment::CounterKeywords(grant)
                        | StaticAbilityFragment::CounterRule(grant) => {
                            if let Some(value) = ability_evaluation::counter_keywords(
                                self,
                                self.object_ref(source),
                                id,
                                grant,
                            ) {
                                keywords = keywords.union(value);
                            }
                        }
                        _ => (),
                    }
                }
            }
        }
        keywords.union(self.live_static_keywords(id))
    }
    pub(super) fn apply_base_stat_layers(&self, id: CardId, mut stats: Stats) -> Stats {
        let object = self.object_ref(id);
        let cursed = self.cursed_role_timestamp(object);
        let mut power_time = cursed;
        let mut toughness_time = cursed;
        if cursed.is_some() {
            stats = Stats {
                power: 1,
                toughness: 1,
            };
        }
        if let Some(state) = self.roles() {
            for effect in &state.base_stats {
                if effect.recipient != object {
                    continue;
                }
                if effect.static_source {
                    let source = self.object(effect.source.card);
                    if source.zone != Zone::Battlefield
                        || self.object_ref(effect.source.card) != effect.source
                    {
                        continue;
                    }
                    let Some(spec) = source.card.base_stat_setter() else {
                        continue;
                    };
                    if !self.continuous_fragment_available(effect.source.card, |fragment| {
                        matches!(fragment, StaticAbilityFragment::BaseStatSetter(setter) if *setter == spec)
                    }) {
                        continue;
                    }
                    if spec.own_turn && self.state.active != source.controller {
                        continue;
                    }
                    if spec.condition.is_some_and(|condition| {
                        self.source_stat_value(condition, effect.source, source.controller) == 0
                    }) {
                        continue;
                    }
                }
                if let Some(power) = effect.power
                    && power_time.is_none_or(|t| effect.timestamp > t)
                {
                    stats.power = power;
                    power_time = Some(effect.timestamp);
                }
                if let Some(toughness) = effect.toughness
                    && toughness_time.is_none_or(|t| effect.timestamp > t)
                {
                    stats.toughness = toughness;
                    toughness_time = Some(effect.timestamp);
                }
            }
        }
        if self.state.self_granted_abilities.is_some() {
            for row in self.stat_grants(object, false) {
                if !row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                    || !self.self_grant_available(row.recipient, row.timestamp)
                {
                    continue;
                }
                let Some(time) = row.effect_timestamp else {
                    continue;
                };
                let (value, sets_toughness) = match row.kind {
                    SelfGrantedAbilityKind::ControllerHandPower => {
                        (StatValue::ControllerHandSize, false)
                    }
                    SelfGrantedAbilityKind::ControllerLandStats => (
                        StatValue::Count(CountFilter::controlled(crate::cards::LAND_KIND)),
                        true,
                    ),
                    SelfGrantedAbilityKind::SourceCounterStats(kind) => {
                        (StatValue::SourceCounters(kind), true)
                    }
                    _ => continue,
                };
                let amount = self.stat_value(value, object, self.object(id).controller);
                if power_time.is_none_or(|old| time > old) {
                    stats.power = amount;
                    power_time = Some(time);
                }
                if sets_toughness && toughness_time.is_none_or(|old| time > old) {
                    stats.toughness = amount;
                    toughness_time = Some(time);
                }
            }
        }
        stats = self.apply_live_base_stat_layers(id, stats, &mut power_time, &mut toughness_time);
        for (time, (power, toughness)) in characteristic_layers::base_changes(self, id) {
            if power_time.is_none_or(|old| time > old) {
                stats.power = power;
                power_time = Some(time);
            }
            if toughness_time.is_none_or(|old| time > old) {
                stats.toughness = toughness;
                toughness_time = Some(time);
            }
        }
        stats
    }
    fn live_static_slot_available(&self, row: &LiveStaticSourceView, index: usize) -> bool {
        self.continuous_fragment_available(row.source.card, |fragment| matches!(fragment,
            StaticAbilityFragment::LiveBase(slot, _) | StaticAbilityFragment::LiveBonus(slot, _)
            | StaticAbilityFragment::LiveKeywords(slot, _) | StaticAbilityFragment::LiveBlockRestriction(slot, _)
            if usize::from(*slot) == index))
    }
    fn live_static_applies(
        &self,
        row: &LiveStaticSourceView,
        effect: &LiveStaticEffect,
        index: usize,
        id: CardId,
    ) -> bool {
        self.live_static_slot_available(row, index)
            && ability_world::CharacteristicWorld::live_applies(self, row.source, effect, id)
    }
    fn live_stat_index(&self) -> &LiveStatIndex {
        self.live_stat_index.get_or_init(|| {
            let mut index = LiveStatIndex::default();
            let Some(roles) = self.roles() else {
                return index;
            };
            // A standalone query has no surrounding action-menu index. Resolve
            // the color of each exact ability origin once for the entire board.
            let chosen_colors = LazyCell::new(|| {
                let mut colors = linear::IdMap::<Option<crate::cards::ChoiceColor>>::default();
                ability_evaluation::during_visit(self.world, || {
                    for row in legality_work::rows(self.entry_values()) {
                        if let EntryChoiceValue::Color(color) = row.value
                            && self.ability_origin(row.object.card) == row.origin
                        {
                            *colors.entry(linear::identity(Some(row.object))) = Some(color);
                        }
                    }
                });
                colors
            });
            for (position, row) in roles.live_static.iter().enumerate() {
                legality_work::charge(row.effects.len());
                // Keep each provider's exclusions together. A mixed source
                // could otherwise have a signed bonus between two of its own
                // grants, requiring more than one prefix position per source.
                let group_colors = row.effects.iter().all(|effect| {
                    (effect.bonus_power == 0 && effect.bonus_toughness == 0)
                        || (matches!(
                            effect.recipients,
                            LiveStatRecipients::ColoredCreaturesYouControl(_)
                                | LiveStatRecipients::OtherColoredCreaturesYouControl(_)
                                | LiveStatRecipients::ChosenColorCreaturesYouControl
                        ) && effect.condition.is_none()
                            && can_sum_fixed(Stats {
                                power: effect.bonus_power,
                                toughness: effect.bonus_toughness,
                            }))
                });
                for (slot, effect) in row.effects.iter().enumerate() {
                    let id = (position, slot);
                    if effect.power.is_some() || effect.toughness.is_some() {
                        if effect.recipients
                            == crate::cards::LiveStatRecipients::EnchantedPlayerCreatures
                            && effect.condition.is_none()
                        {
                            legality_work::enchanted_player_layer_rows(1);
                            let aura = self.object(row.source.card);
                            if aura.zone == Zone::Battlefield
                                && self.object_ref(row.source.card) == row.source
                                && let Some(player) = aura.attached_to_player
                                && self.live_static_slot_available(row, slot)
                            {
                                for (axis, value) in
                                    [effect.power, effect.toughness].into_iter().enumerate()
                                {
                                    let current =
                                        &mut index.enchanted_player_bases[player.index()][axis];
                                    if let Some(value) = value {
                                        let candidate = LiveBaseCandidate {
                                            timestamp: row.timestamp,
                                            slot: id,
                                            source: row.source,
                                            value,
                                        };
                                        if current.is_none_or(|previous| {
                                            candidate.priority() > previous.priority()
                                        }) {
                                            *current = Some(candidate);
                                        }
                                    }
                                }
                            }
                        } else {
                            index.bases.push(id);
                        }
                    }
                    if effect.bonus_power != 0 || effect.bonus_toughness != 0 {
                        if group_colors {
                            let provider = self.object(row.source.card);
                            if provider.zone == Zone::Battlefield
                                && self.object_ref(row.source.card) == row.source
                                && self.live_static_slot_available(row, slot)
                            {
                                let group = match effect.recipients {
                                    LiveStatRecipients::ColoredCreaturesYouControl(color) => {
                                        Some((provider.text_changes.color(color), None))
                                    }
                                    LiveStatRecipients::OtherColoredCreaturesYouControl(color) => {
                                        Some((provider.text_changes.color(color), Some(row.source)))
                                    }
                                    LiveStatRecipients::ChosenColorCreaturesYouControl => {
                                        chosen_colors
                                            .get(linear::identity(Some(row.source)))
                                            .copied()
                                            .flatten()
                                            .map(|color| (color, None))
                                    }
                                    _ => None,
                                };
                                if let Some((color, exclude)) = group {
                                    let colors = index
                                        .controlled_colors
                                        .get_or_insert_with(Default::default);
                                    colors[provider.controller.index()][color.index()].add(
                                        index.bonuses.len(),
                                        Stats {
                                            power: effect.bonus_power,
                                            toughness: effect.bonus_toughness,
                                        },
                                        exclude,
                                    );
                                }
                            }
                        } else {
                            index.bonuses.push(id);
                        }
                    }
                    if effect.keywords != Keywords::NONE {
                        index.keywords.push(id);
                    }
                    if effect.cannot_block_subtype.is_some() {
                        index.blockers.push(id);
                    }
                }
            }
            index
        })
    }
    fn live_stat_value(&self, value: LiveStatValue, source: ObjectRef) -> i128 {
        match value {
            LiveStatValue::Fixed(value) => value,
            LiveStatValue::ControllerLife => self.life(self.object(source.card).controller),
            LiveStatValue::ControllerCreatureCount => self.source_stat_value(
                StatValue::Count(CountFilter::controlled(1)),
                source,
                self.object(source.card).controller,
            ),
        }
    }
    pub(super) fn apply_live_base_stat_layers(
        &self,
        id: CardId,
        mut stats: Stats,
        power_time: &mut Option<u64>,
        toughness_time: &mut Option<u64>,
    ) -> Stats {
        let Some(roles) = self.roles() else {
            return stats;
        };
        let index = self.live_stat_index();
        let target = self.object(id);
        let bases = index.enchanted_player_bases[target.controller.index()];
        let mut selected = if bases.iter().any(Option::is_some)
            && target.zone == Zone::Battlefield
            && self.kinds(id) & 1 != 0
        {
            bases
        } else {
            [None; 2]
        };
        for &(position, slot) in legality_work::rows(&index.bases) {
            let row = &roles.live_static[position];
            let effect = &row.effects[slot];
            if !self.live_static_applies(row, effect, slot, id) {
                continue;
            }
            for (old, value) in selected.iter_mut().zip([effect.power, effect.toughness]) {
                if let Some(value) = value {
                    let candidate = LiveBaseCandidate {
                        timestamp: row.timestamp,
                        slot: (position, slot),
                        source: row.source,
                        value,
                    };
                    if old.is_none_or(|previous| candidate.priority() > previous.priority()) {
                        *old = Some(candidate);
                    }
                }
            }
        }
        for (base, (stat, time)) in selected.into_iter().zip([
            (&mut stats.power, power_time),
            (&mut stats.toughness, toughness_time),
        ]) {
            if let Some(candidate) = base
                && time.is_none_or(|old| candidate.timestamp > old)
            {
                *stat = self.live_stat_value(candidate.value, candidate.source);
                *time = Some(candidate.timestamp);
            }
        }
        stats
    }
    pub(super) fn live_static_bonus(&self, id: CardId) -> Stats {
        let mut stats = Stats::default();
        if let Some(roles) = self.roles() {
            let index = self.live_stat_index();
            let target = self.object(id);
            let groups = index.controlled_colors.as_ref().and_then(|colors| {
                (target.zone == Zone::Battlefield && self.kinds(id) & 1 != 0)
                    .then(|| (&colors[target.controller.index()], self.world.colors(id)))
            });
            let add_group = |stats: &mut Stats, position: usize| {
                if let Some((colors, mask)) = groups {
                    for (color, bonuses) in colors.iter().enumerate() {
                        if mask & (1 << color) != 0 {
                            *stats += bonuses.between(position, position + 1, self.object_ref(id));
                        }
                    }
                }
            };
            for (i, &(position, slot)) in legality_work::rows(&index.bonuses).iter().enumerate() {
                add_group(&mut stats, i);
                let row = &roles.live_static[position];
                let effect = &row.effects[slot];
                if self.live_static_applies(row, effect, slot, id) {
                    stats += Stats {
                        power: effect.bonus_power,
                        toughness: effect.bonus_toughness,
                    };
                }
            }
            add_group(&mut stats, index.bonuses.len());
        }
        stats
    }
    pub(super) fn live_static_keywords(&self, id: CardId) -> Keywords {
        let mut keywords = Keywords::NONE;
        if let Some(roles) = self.roles() {
            for &(position, slot) in legality_work::rows(&self.live_stat_index().keywords) {
                let row = &roles.live_static[position];
                let effect = &row.effects[slot];
                if self.live_static_applies(row, effect, slot, id) {
                    keywords = keywords.union(effect.keywords);
                }
            }
        }
        keywords
    }
    pub(super) fn live_static_forbids_block(&self, blocker: CardId, attacker: CardId) -> bool {
        self.roles().is_some_and(|roles| {
            legality_work::rows(&self.live_stat_index().blockers)
                .iter()
                .any(|&(position, slot)| {
                    let row = &roles.live_static[position];
                    let effect = &row.effects[slot];
                    self.live_static_applies(row, effect, slot, blocker)
                        && effect.cannot_block_subtype.is_some_and(|subtype| {
                            self.granted_subtypes(attacker)
                                .has(self.object(attacker).card, subtype)
                        })
                })
        })
    }
    pub(super) fn cursed_role_timestamp(&self, recipient: ObjectRef) -> Option<u64> {
        self.roles().and_then(|r| {
            r.attached
                .iter()
                .filter(|v| {
                    v.recipient == recipient
                        && self.on_battlefield(v.aura.card)
                        && self.object_ref(v.aura.card) == v.aura
                        && self.object(v.aura.card).card.role() == Some(RoleKind::Cursed)
                        && self.object(v.aura.card).attached_to == Some(recipient)
                        && self.continuous_fragment_available(v.aura.card, |fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::PredefinedRoleBase
                            )
                        })
                })
                .map(|v| v.timestamp)
                .max()
        })
    }
    pub(super) fn continuous_group_available(
        &self,
        source: ObjectRef,
        index: usize,
        group: &crate::cards::StaticAbilityGroup,
    ) -> bool {
        self.object(source.card).zone != Zone::PhasedOut
            // The query preserves entry choices and copy origins. Use the
            // underlying world's entry index when visiting many providers.
            && entry_modes::group_enabled(self.world, source, group)
            && self
                .evaluation
                .as_ref()
                .is_none_or(|evaluation| evaluation.group_available(source, index))
    }
    pub(super) fn continuous_fragment_available(
        &self,
        source: CardId,
        matches: impl Fn(&StaticAbilityFragment) -> bool,
    ) -> bool {
        if self.object(source).zone == Zone::PhasedOut {
            return false;
        }
        if !self.on_battlefield(source) {
            return true;
        }
        let evaluation = self.evaluation.as_ref();
        // Ordinary static groups retain the no-removal fast path.
        if evaluation.is_none()
            && !CharacteristicWorld::recipe(self, source)
                .definition
                .has_conditional_static_groups()
        {
            return true;
        }
        let reference = self.object_ref(source);
        let mut bound = false;
        let mut available = false;
        for (index, group) in CharacteristicWorld::recipe(self, source)
            .definition
            .static_ability_groups()
            .iter()
            .enumerate()
        {
            if group.fragments.iter().any(&matches) {
                bound = true;
                available |= self.continuous_group_available(reference, index, group);
            }
        }
        assert!(
            bound,
            "continuous helper has no immutable source-group identity"
        );
        available
    }
    #[cfg(feature = "test-support")]
    pub(super) fn static_ward_grants(&self, recipient: CardId) -> Vec<GrantedAbilityView> {
        self.static_ward_grants_from(recipient, self.world.static_sources())
    }

    pub(super) fn static_ward_grants_from(
        &self,
        recipient: CardId,
        providers: &[CardId],
    ) -> Vec<GrantedAbilityView> {
        let mut grants = Vec::new();
        for &id in legality_work::rows(providers) {
            let provider = self.object(id);
            if !(provider.zone == Zone::Battlefield
                || provider.zone == Zone::Command && provider.card.is_emblem())
            {
                continue;
            }
            let source = self.reference(id);
            for (index, group) in self
                .object(id)
                .card
                .static_ability_groups()
                .iter()
                .enumerate()
            {
                if self
                    .evaluation
                    .as_ref()
                    .is_some_and(|e| !e.group_available(source, index))
                {
                    continue;
                }
                for fragment in group.fragments {
                    let ability = match *fragment {
                        StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
                            kinds,
                            ward,
                            ..
                        } if self.world.own_turn_source_or_controlled_creature_kind(
                            source, recipient, kinds,
                        ) =>
                        {
                            Some(ward)
                        }
                        StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
                            other,
                            ward,
                            ..
                        } if self
                            .world
                            .controlled_transformed_matches(source, recipient, other) =>
                        {
                            Some(ward)
                        }
                        StaticAbilityFragment::SourceConditionalWard { .. }
                        | StaticAbilityFragment::ConditionalWard { .. }
                        | StaticAbilityFragment::CounterBearingPermanentWard { .. }
                        | StaticAbilityFragment::ControlledPermanentWard { .. } => self
                            .world
                            .conditional_ward_ability(source, recipient, *fragment),
                        StaticAbilityFragment::ControlledCreatureTrigger {
                            ability,
                            other,
                            nontoken,
                        } if self.world.controlled_creature_trigger_applies(
                            source, recipient, other, nontoken,
                        ) =>
                        {
                            Some(ability)
                        }
                        StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability }
                            if self.world.controlled_creature_trigger_applies(
                                source, recipient, false, false,
                            ) && self.world.kinds(recipient) & 16 != 0 =>
                        {
                            Some(ability)
                        }
                        _ => None,
                    };
                    if let Some(ability) = ability
                        && let Some(trigger) =
                            self.object(id).card.triggers().get(usize::from(ability))
                        && trigger.condition.is_granted()
                        && trigger.condition.event() == TriggerCondition::Ward
                        && let Some(timestamp) = transaction::metadata(
                            ability_evaluation::provider_time(self.world, source),
                            "missing Ward provider",
                        )
                    {
                        grants.push(GrantedAbilityView {
                            grantor: source,
                            granting_card: self.object(id).card,
                            created_with_words: TextChanges::default(),
                            ability: Some(ability),
                            static_rule: None,
                            conditional_self_death: false,
                            grantor_controller: self.object(id).controller,
                            timestamp,
                        });
                    }
                }
            }
        }
        grants
    }
    /// The indexed attachment/harness observer may only dispatch a slot that
    /// this static fragment actually grants to this recipient (CR 113.2c).
    pub(super) fn indexed_static_triggers(
        &self,
        grant: AttachmentTriggerView,
        only_slot: Option<usize>,
    ) -> Vec<AttachmentTriggerView> {
        let mut instances = Vec::new();
        let attached = grant.recipient != grant.grantor;
        let groups = grant.granting_card.static_ability_groups();
        for (group_index, group) in groups.iter().enumerate() {
            if !self.continuous_group_available(grant.grantor, group_index, group) {
                continue;
            }
            for (fragment_index, fragment) in group.fragments.iter().enumerate() {
                let slot = match *fragment {
                    StaticAbilityFragment::HarnessedTrigger(ability) if !attached => ability,
                    StaticAbilityFragment::SourceConditionalDeathTrigger { ability, condition }
                        if !attached
                            && matches!(
                                grant.granting_card.triggers()[usize::from(ability)]
                                    .condition
                                    .event(),
                                TriggerCondition::BattlefieldDeparture(_)
                            )
                            && self.world.value(condition, grant.grantor.card) != 0 =>
                    {
                        ability
                    }
                    StaticAbilityFragment::OtherEnchantmentStepTrigger(ability)
                        if attached && self.world.kinds(grant.recipient.card) & 32 != 0 =>
                    {
                        ability
                    }
                    StaticAbilityFragment::AttachmentTrigger(ability) if attached => ability,
                    StaticAbilityFragment::AttachmentConditionalTrigger { ability, condition }
                        if attached && self.world.value(condition, grant.grantor.card) != 0 =>
                    {
                        ability
                    }
                    _ => continue,
                };
                if only_slot.is_some_and(|index| index != usize::from(slot)) {
                    continue;
                }
                if let Some(instance) =
                    self.static_trigger_instance(grant, slot, group.line, fragment_index)
                {
                    instances.push(instance);
                }
            }
        }
        instances
    }
    fn static_trigger_instance(
        &self,
        grant: AttachmentTriggerView,
        slot: u16,
        line: u16,
        fragment: usize,
    ) -> Option<AttachmentTriggerView> {
        let fragment = u16::try_from(fragment).ok()?;
        let timestamp = if let Some(evaluation) = &self.evaluation {
            evaluation.result.objects[grant.recipient.card as usize]
                .grants
                .iter()
                .find(|key| {
                    key.source == grant.grantor
                        && key.granting_card == grant.granting_card
                        && key.kind == ability_order::GrantedAbilityKind::TriggeredTemplate(slot)
                        && key.fragment == Some((line, fragment))
                })?
                .timestamp
        } else {
            ability_evaluation::timestamp(self.world, grant.grantor)
        };
        Some(AttachmentTriggerView {
            static_origin: Some(StaticTriggerOrigin {
                provider: grant.grantor,
                line,
                fragment,
                // A copy provider retains its grant identity through a pure
                // layer retimestamp and renews it on an actual reattachment.
                timestamp: grant.origin.unwrap_or(timestamp),
                ability: slot,
            }),
            ..grant
        })
    }
    pub(super) fn self_grant_available(&self, source: ObjectRef, timestamp: u64) -> bool {
        self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && self
                .evaluation
                .as_ref()
                .is_none_or(|value| value.has_self_grant(source.card, timestamp))
    }
    pub(super) fn granted_target_tax(&self, id: CardId) -> u64 {
        self.evaluation.as_ref().map_or(0, |evaluation| {
            evaluation.result.objects[id as usize]
                .grants
                .iter()
                .filter_map(|grant| match grant.kind {
                    ability_order::GrantedAbilityKind::TargetTax(amount) => Some(u64::from(amount)),
                    _ => None,
                })
                .fold(0, u64::saturating_add)
        })
    }
    pub(super) fn has_attached_intimidate(&self, bearer: ObjectRef) -> bool {
        self.object_ref(bearer.card) == bearer
            && self.evaluation.as_ref().is_some_and(|value| {
                value.result.objects[bearer.card as usize]
                    .grants
                    .iter()
                    .any(|grant| grant.kind == ability_order::GrantedAbilityKind::Intimidate)
            })
    }
    pub(super) fn equipped_death_multiplier_available(
        &self,
        bearer: CardId,
        source: ObjectRef,
    ) -> bool {
        self.evaluation.as_ref().is_none_or(|value| {
            value.result.objects[bearer as usize]
                .grants
                .iter()
                .any(|grant| {
                    grant.source == source
                        && grant.kind
                            == ability_order::GrantedAbilityKind::EquippedCreatureDeathMultiplier
                })
        })
    }
    pub(super) fn linked_exile_activation_grant_mana_only(
        &self,
        recipient: CardId,
        provider: ObjectRef,
        matches: impl Fn(&StaticAbilityFragment) -> bool,
    ) -> Option<bool> {
        use ability_order::GrantedAbilityKind;
        if let Some(evaluation) = &self.evaluation {
            let mut mana_only = None;
            for grant in &evaluation.result.objects[recipient as usize].grants {
                if grant.source != provider {
                    continue;
                }
                match grant.kind {
                    GrantedAbilityKind::LinkedExileActivations => return Some(false),
                    GrantedAbilityKind::LinkedExileManaActivations => mana_only = Some(true),
                    _ => {}
                }
            }
            mana_only
        } else {
            self.continuous_fragment_available(provider.card, matches)
                .then_some(false)
        }
    }

    pub(super) fn visit_granted_protections(
        &self,
        id: CardId,
        mut visit: impl FnMut(ability_order::SourceProtection),
    ) {
        if let Some(evaluation) = &self.evaluation {
            for grant in &evaluation.result.objects[id as usize].grants {
                if let ability_order::GrantedAbilityKind::ProtectionFrom(rule) = grant.kind {
                    visit(rule);
                }
            }
        }
    }

    /// Check a current planeswalker in this evaluation. The recipient's
    /// layer-six grants already reflect controller changes and removal.
    pub(super) fn walker_has_attack_limit(&self, id: CardId) -> bool {
        let printed = |f: &StaticAbilityFragment| {
            matches!(f, StaticAbilityFragment::SourcePlaneswalkerAttackLimit)
        };
        if self.object(id).card.static_fragments().any(printed)
            && self.continuous_fragment_available(id, printed)
        {
            return true;
        }
        self.evaluation.as_ref().is_some_and(|evaluation| {
            evaluation.result.objects[id as usize]
                .grants
                .iter()
                .any(|grant| {
                    matches!(
                        grant.kind,
                        ability_order::GrantedAbilityKind::PlaneswalkerAttackLimit
                    )
                })
        })
    }

    /// Enumerate exactly the grant rows exposed in the frozen object view,
    /// retaining the layer-six identities for batch dispatch by slot.
    pub(super) fn visible_ability_grants(
        &self,
        id: CardId,
    ) -> Option<impl Iterator<Item = &ability_order::GrantedAbilityKey>> {
        let result = &self.evaluation.as_ref()?.result;
        let grants = &result.objects[id as usize].grants;
        let (ordinary, ordered) = match &result.shared_activations {
            Some(shared) => {
                let object = self.object(id);
                let actor = if object.zone == Zone::Graveyard {
                    object.owner
                } else {
                    object.controller
                };
                (&[][..], shared.ordered_for(id, actor, grants))
            }
            None => (&grants[..], Vec::new()),
        };
        Some(
            ordinary
                .iter()
                .chain(ordered.into_iter().map(|(_, grant)| grant))
                .filter(|grant| {
                    !matches!(
                        grant.kind,
                        ability_order::GrantedAbilityKind::LinkedExileActivations
                            | ability_order::GrantedAbilityKind::LinkedExileManaActivations
                    )
                }),
        )
    }

    pub(super) fn ability_availability(&self, id: CardId) -> Option<Box<AbilityAvailabilityView>> {
        let evaluation = self.evaluation.as_ref()?;
        let object = &evaluation.result.objects[id as usize];
        let card = self.object(id);
        let off_battlefield_grant = matches!(card.zone, Zone::Hand | Zone::Graveyard)
            && (!object.grants.is_empty()
                || evaluation.result.has_shared_activation(id, card.owner));
        if !self.on_battlefield(id) && !off_battlefield_grant {
            return None;
        }
        Some(Box::new(AbilityAvailabilityView {
            printed: object.printed,
            printed_keywords: object.printed_keywords,
            grants: self.visible_ability_grants(id)?
                .map(|grant| GrantedAbilityView {
                    grantor: grant.source,
                    granting_card: grant.granting_card,
                    created_with_words: if matches!(grant.kind, ability_order::GrantedAbilityKind::ActivatedTemplate(_))
                        && returned_auras::has_rows(self.world) {
                        returned_auras::activation_words(self.world, grant.source, grant.timestamp)
                    } else {
                        TextChanges::default()
                    },
                    ability: match grant.kind {
                        ability_order::GrantedAbilityKind::ActivatedTemplate(index)
                        | ability_order::GrantedAbilityKind::TriggeredTemplate(index)
                        | ability_order::GrantedAbilityKind::ConditionalSelfDeathTemplate(index) => Some(index),
                        _ => None,
                    },
                    static_rule: match grant.kind {
                        ability_order::GrantedAbilityKind::UntappedSelfKeywords(keywords) =>
                            Some(ability_evaluation::GrantedStaticRule::UntappedSelfKeywords(keywords)),
                        ability_order::GrantedAbilityKind::Intimidate => {
                            Some(ability_evaluation::GrantedStaticRule::Intimidate)
                        }
                        ability_order::GrantedAbilityKind::EquippedCreatureBonus => {
                            Some(ability_evaluation::GrantedStaticRule::EquippedCreatureBonus)
                        }
                        ability_order::GrantedAbilityKind::EquippedCreatureDeathMultiplier => Some(
                            ability_evaluation::GrantedStaticRule::EquippedCreatureDeathMultiplier,
                        ),
                        ability_order::GrantedAbilityKind::PlaneswalkerAttackLimit => {
                            Some(ability_evaluation::GrantedStaticRule::PlaneswalkerAttackLimit)
                        }
                        ability_order::GrantedAbilityKind::TargetTax(amount) => {
                            Some(ability_evaluation::GrantedStaticRule::TargetTax(amount))
                        }
                        ability_order::GrantedAbilityKind::LookAtLibraryTop => {
                            Some(ability_evaluation::GrantedStaticRule::LookAtLibraryTop)
                        }
                        ability_order::GrantedAbilityKind::ProtectionFrom(rule) => Some(match rule {
                            ability_order::SourceProtection::Any(subtype) =>
                                ability_evaluation::GrantedStaticRule::ProtectionFromSubtype(subtype),
                            ability_order::SourceProtection::Creature(subtype) =>
                                ability_evaluation::GrantedStaticRule::ProtectionFromCreatureSubtype(subtype),
                            ability_order::SourceProtection::Quality(quality) =>
                                ability_evaluation::GrantedStaticRule::ProtectionFrom(quality),
                            ability_order::SourceProtection::EachColorPreservingAuras =>
                                ability_evaluation::GrantedStaticRule::ProtectionFromEachColorPreservingAuras,
                        }),
                        _ => None,
                    },
                    conditional_self_death: matches!(
                        grant.kind,
                        ability_order::GrantedAbilityKind::ConditionalSelfDeathTemplate(_)
                    ),
                    grantor_controller: grant.grantor_controller,
                    timestamp: grant.timestamp,
                })
                .collect(),
        }))
    }
    fn object_provided_origin(&self, id: CardId) -> Option<u64> {
        if self.object(id).zone == Zone::Battlefield {
            CharacteristicWorld::provided_origin(self, self.reference(id))
        } else {
            None
        }
    }

    pub(super) fn object_view(&self, id: CardId) -> ObjectView {
        self.object_view_with_provided_origin(id, self.object_provided_origin(id))
    }

    pub(super) fn object_view_with_provided_origin(
        &self,
        id: CardId,
        provided_ability_origin: Option<u64>,
    ) -> ObjectView {
        self.object_view_with::<false>(id, None, provided_ability_origin)
    }
}

impl<W: CharacteristicWorld + ?Sized> CharacteristicQuery<'_, W> {
    // Keep both the read order and the duplicate work charges in metered
    // queries. Only the observation pass may reuse intermediate results.
    fn object_view_with<const OBSERVE: bool>(
        &self,
        id: CardId,
        cached: Option<&ObservedLayers>,
        provided_ability_origin: Option<u64>,
    ) -> ObjectView {
        let obj = self.object(id);
        let definition = if obj.zone == Zone::Stack {
            self.effective_spell_card(id)
        } else {
            obj.card
        };
        let inset = definition.inset_parent().is_some();
        let off_board = cached.filter(|layers| !layers.key.battlefield);
        let (base, stats) = if let Some(layers) = off_board {
            (layers.stats, layers.stats)
        } else if inset {
            (Stats::default(), Stats::default())
        } else {
            self.layered_stats(id)
        };
        let kinds = cached.map_or_else(|| self.current_kinds(id), |layers| layers.kinds);
        let subtypes = OnceCell::new();
        let granted_subtypes = || {
            if OBSERVE {
                *subtypes.get_or_init(|| {
                    cached.map_or_else(|| self.granted_subtypes(id), |layers| layers.subtypes)
                })
            } else {
                self.granted_subtypes(id)
            }
        };
        let creature = || {
            if OBSERVE {
                kinds & 1 != 0
            } else {
                self.is_creature(id)
            }
        };
        let entry_controller_this_turn = self.entry_controller_this_turn(self.object_ref(id));
        let loyalty_usage = self.source_loyalty_usage(id, kinds);
        let reference = self.reference(id);
        let loyalty_count = loyalty_usage.count(self.world.game(), reference);
        let (enchanted_or_equipped, modifying_attachment) = if obj.zone == Zone::Battlefield {
            let links = self
                .attachment_sources_for(self.contributor_providers.get().map(AsRef::as_ref), id);
            self.attachment_status_from(reference, links)
        } else {
            (false, false)
        };
        let counters = self.counter_amounts(id);
        ObjectView {
            text_changes: obj.text_changes,
            commander: self.game.is_commander(obj.owner, self.reference(id)),
            source_mana_value: self.source_mana_value(id),
            additional_triggers: trigger_multiplicity::additional_triggers_with_power(
                self,
                id,
                stats.power,
            ),
            additional_creature_death_triggers:
                trigger_multiplicity::additional_creature_death_triggers(self, id),
            active_entry_mode: entry_modes::active_mode(self, self.object_ref(id)),
            room_doors: rooms::doors(self, id),
            prepared: self.is_prepared(self.object_ref(id)),
            harnessed: CharacteristicWorld::harnessed(self, id).then_some(true),
            abilities: self.ability_availability(id),
            copied_triggers: copied_triggers::templates(self, id),
            acquired_triggers: borrowed_activations::chosen_trigger_donor(self, id)
                .filter(|_| self.printed_abilities_available(id))
                .map(Box::new),
            kinds,
            colors: cached.map_or_else(
                || CharacteristicWorld::colors(self, id),
                |layers| layers.colors,
            ),
            effective_legendary: if let Some(layers) = cached {
                layers.effective_legendary
            } else {
                let intrinsic = self
                    .recipe(id)
                    .overrides
                    .and_then(|o| o.legendary)
                    .unwrap_or_else(|| definition.is_legendary());
                let effective = CharacteristicWorld::legendary(self, id);
                (effective != intrinsic).then_some(effective)
            },
            snow: cached.map_or_else(|| CharacteristicWorld::snow(self, id), |layers| layers.snow),
            granted_subtypes: granted_subtypes(),
            entry_choice: self.raw_entry_value(self.object_ref(id)),
            saddled: self.is_saddled(self.object_ref(id)),
            id,
            reference: self.object_ref(id),
            card: definition,
            name: cached.map_or_else(|| CharacteristicWorld::name(self, id), |layers| layers.name),
            owner: obj.owner,
            controller: obj.controller,
            battle_protector: self.world.battle_protector(self.object_ref(id)),
            zone: obj.zone,
            phased_out: obj.zone == Zone::PhasedOut,
            tapped: obj.tapped,
            summoning_sick: obj.summoning_sick,
            entered_from_cast_spell: obj.entered_from_cast_spell,
            escaped: obj.cast_marker == Some(CastMarker::Escape),
            cast_for_warp: obj.cast_marker == Some(CastMarker::Warp),
            cast_for_impending: obj.cast_marker == Some(CastMarker::Impending),
            exile_on_exit: self
                .world
                .game()
                .marked_for_exile_on_exit(self.object_ref(id)),
            damage: obj.damage,
            damaged_this_turn: obj.turn_history.damaged(),
            dealt_damage_this_turn: obj.dealt_damage_this_turn(),
            dealt_combat_damage_this_incarnation: obj.incarnation_history.dealt_combat_damage(),
            renowned: obj.incarnation_history.renowned(),
            monstrous: obj.incarnation_history.monstrous(),
            counters: counters.to_owned(),
            used_abilities: obj.used_abilities,
            loyalty_activated_this_turn: loyalty_usage.used(),
            loyalty_uses_with_two_allowed: loyalty_usage.uses_with_extra_permission(),
            multiple_loyalty_uses: (loyalty_count > 1).then_some(loyalty_count),
            loyalty_twice_allowed_for: loyalty_usage.twice_allowed_for(),
            class_level: (obj.zone == Zone::Battlefield
                && (obj.class_level > 1 || granted_subtypes().has(definition, "Class")))
            .then_some(obj.class_level),
            exhausted_abilities: obj.used_abilities & obj.card.exhaust_mask(),
            entered_this_turn: entry_controller_this_turn.is_some(),
            entry_controller_this_turn,
            power_up_uses: self.power_up_use_views(self.object_ref(id)),
            face: self
                .game()
                .face_view(self.object_ref(id), self.recipe(id).face_structure()),
            attached_to: obj.attached_to,
            attached_to_player: obj.attached_to_player,
            modified: obj.zone == Zone::Battlefield
                && kinds & 1 != 0
                && (counters.has_any() || modifying_attachment),
            enchanted_or_equipped,
            attacking: CharacteristicWorld::attacking(self, id),
            power: stats.power,
            toughness: stats.toughness,
            power_above_base: obj.zone == Zone::Battlefield
                && creature()
                && stats.power > base.power,
            keywords: off_board.map_or_else(|| self.keywords(id), |layers| layers.keywords),
            toxic: self.toxic_value(id),
            // Last-known values describe the whole permanent, not the
            // transformable faces of an individual component (CR 731.2i).
            copy_recipe: self.stored_recipe(id).map(|recipe| {
                if self
                    .roles()
                    .and_then(|roles| roles.merged_permanent(self.reference(id)))
                    .is_some()
                {
                    recipe.with_faces(copies::CopyFaces::Single)
                } else {
                    recipe
                }
            }),
            temporary_copy: if obj.zone == Zone::Battlefield {
                self.world
                    .temporary_copy_view(self.object_ref(id))
                    .map(Box::new)
            } else {
                None
            },
            provided_ability_origin,
            token: if !obj.is_token() {
                None
            } else if obj.is_copy_token() {
                // Layer 1b masks the creation recipe without changing token
                // status. Describe the public face in views and departure LKI.
                transaction::metadata(
                    self.stored_recipe(id).or_else(|| {
                        (obj.zone == Zone::Outside || self.face_down(id))
                            .then(|| CopyRecipe::new(obj.card))
                    }),
                    "missing live token recipe",
                )
                .map(|recipe| recipe.token_info())
            } else {
                obj.card.token_info().copied()
            },
            emblem: obj.card.emblem_info(),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<W: CharacteristicWorld + ?Sized> CharacteristicWorld for CharacteristicQuery<'_, W> {
    fn subtypes(&self, id: CardId) -> GrantedSubtypes {
        // All predicates on this world must use the same layer-four facts,
        // including mixed and exclusionary grants like non-Human attackers.
        // The index is built against the borrowed world, never this wrapper.
        if self
            .stat_providers
            .get()
            .and_then(Option::as_ref)
            .is_some_and(|index| index.controlled_subtypes.is_some())
            && let Some(grants) = self.shared_creature_types().grants[id as usize]
        {
            return grants;
        }
        // The census has no entry for a noncreature or a card in another zone.
        subtypes::in_world(self, id)
    }

    fn sacrifice_prohibited(&self, id: CardId) -> bool {
        self.sacrifice_is_prohibited(id)
    }
    fn sacrifice_payment_prohibited(&self, id: CardId) -> bool {
        self.sacrifice_cost_is_prohibited(id)
    }
    fn power(&self, id: CardId) -> i128 {
        self.stats(id).power
    }
    fn effective_keywords(&self, id: CardId) -> Keywords {
        self.keywords(id)
    }
    fn controlled_creature_power_at_least(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        minimum: i32,
    ) -> usize {
        self.controlled_creature_power_count(player, exclude, i128::from(minimum)..)
    }
    fn visit_controlled_creature_stats(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        visit: &mut dyn FnMut(Stats),
    ) {
        legality_work::charge(self.state.objects.len());
        for id in 0..self.state.objects.len() {
            let id = id as CardId;
            let object = self.object(id);
            if object.zone == Zone::Battlefield
                && object.controller == player
                && exclude.is_none_or(|source| self.reference(id) != source)
                && self.is_creature(id)
            {
                visit(self.stats(id));
            }
        }
    }
    fn distinct_controlled_creature_powers(&self, controller: Player) -> usize {
        CharacteristicQuery::distinct_controlled_creature_powers(self, controller)
    }
    fn departed_source_counter_count(&self, source: ObjectRef, kind: CounterKind) -> Option<u64> {
        self.world.departed_source_counter_count(source, kind)
    }
    fn game(&self) -> &Game {
        self.game
    }
    fn day_night(&self) -> Option<crate::cards::DayNight> {
        self.world.day_night()
    }
    fn projected_craft_materials(&self, source: ObjectRef) -> &[ObjectRef] {
        self.world.projected_craft_materials(source)
    }
    fn object(&self, id: CardId) -> &Object {
        self.world.object(id)
    }
    fn hand_card_counts(&self) -> [usize; 2] {
        *self
            .hand_card_counts
            .get_or_init(|| self.world.hand_card_counts())
    }
    fn source_loyalty_usage(&self, id: CardId, kinds: u16) -> LoyaltyUsage {
        self.world.source_loyalty_usage(id, kinds)
    }
    fn prospective_entrant(&self) -> Option<CardId> {
        self.world.prospective_entrant()
    }
    fn ability_origin(&self, id: CardId) -> Option<u64> {
        self.world.ability_origin(id)
    }
    fn borrowed_slots_state(&self) -> &borrowed_activations::SlotRows {
        self.world.borrowed_slots_state()
    }
    fn borrowed_slots(&self) -> &[borrowed_activations::SlotRow] {
        self.world.borrowed_slots()
    }
    fn graveyard_borrowing_state(&self) -> &graveyard_borrowing::Rows {
        self.world.graveyard_borrowing_state()
    }
    fn graveyard_borrowing(&self) -> &[graveyard_borrowing::Row] {
        self.world.graveyard_borrowing()
    }
    fn visit_active_borrowed_uses(&self, record: &mut dyn FnMut(ObjectRef, u64)) {
        self.world.visit_active_borrowed_uses(record)
    }
    fn stored_recipe(&self, id: CardId) -> Option<CopyRecipe> {
        self.world.stored_recipe(id)
    }
    fn copy_rows_state(&self) -> &copies::Rows {
        self.world.copy_rows_state()
    }
    fn provided_origin(&self, object: ObjectRef) -> Option<u64> {
        self.world.provided_origin(object)
    }
    fn temporary_copy_rows_state(&self) -> &temporary_copy::Rows {
        self.world.temporary_copy_rows_state()
    }
    fn face_down(&self, id: CardId) -> bool {
        self.world.face_down(id)
    }
    fn temporary_copy_view(&self, object: ObjectRef) -> Option<TemporaryCopyView> {
        self.world.temporary_copy_view(object)
    }
    fn controls(&self) -> Option<&continuous_control::ControlState> {
        self.world.controls()
    }
    fn has_enduring_story(&self, player: Player) -> bool {
        self.world.has_enduring_story(player)
    }
    fn has_citys_blessing(&self, player: Player) -> bool {
        self.world.has_citys_blessing(player)
    }
    fn creatures_died(&self) -> u64 {
        self.world.creatures_died()
    }
    fn non_zombie_creature_died(&self) -> bool {
        self.world.non_zombie_creature_died()
    }
    fn controlled_creatures_died(&self, player: Player) -> u64 {
        self.world.controlled_creatures_died(player)
    }
    fn card_left_graveyard(&self, player: Player) -> bool {
        self.world.card_left_graveyard(player)
    }
    fn graveyard_departure_count(&self, player: Player) -> u64 {
        self.world.graveyard_departure_count(player)
    }
    fn food_sacrificed(&self, player: Player) -> bool {
        self.world.food_sacrificed(player)
    }
    fn permanents_sacrificed(&self, player: Player) -> u64 {
        self.world.permanents_sacrificed(player)
    }
    fn zone_change_turn_history(&self) -> turn_facts::ZoneChangeTurnHistory {
        self.world.zone_change_turn_history()
    }
    fn static_sources(&self) -> &[CardId] {
        self.world.static_sources()
    }
    fn contributor_providers(&self) -> Option<std::rc::Rc<ContributorProviders>> {
        self.contributor_providers
            .get()
            .cloned()
            .or_else(|| self.world.contributor_providers())
    }
    fn trigger_multiplier_sources(&self) -> &[CardId] {
        self.world.trigger_multiplier_sources()
    }
    fn equipped(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && self
                .attachment_sources_for(self.contributor_providers().as_deref(), id)
                .iter()
                .any(|&source| self.is_equipment(source))
    }
    fn attachment_sources(&self) -> &[CardId] {
        self.world.attachment_sources()
    }
    fn has_attachment_sources(&self) -> bool {
        self.world.has_attachment_sources()
    }
    fn roles(&self) -> Option<&roles::RoleState> {
        self.world.roles()
    }
    fn characteristic_row_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        self.world.characteristic_row_owner()
    }
    fn graveyard_card_type_masks(&self) -> [u16; 2] {
        // This query preserves off-battlefield kinds and zones. Its owner
        // world supplies the corresponding board or payment projection.
        *self
            .graveyard_card_type_masks
            .get_or_init(|| self.world.graveyard_card_type_masks())
    }
    // This query preserves the underlying name, controller and zone. Share
    // exactly that earlier-layer fact without sharing the full layer cache.
    fn controlled_battlefield_name_count(&self, controller: Player, name: &'static str) -> usize {
        self.world
            .controlled_battlefield_name_count(controller, name)
    }
    fn legendary(&self, id: CardId) -> bool {
        self.world.legendary(id)
    }
    fn entry_rows(&self) -> &entry_choices::Rows {
        self.world.entry_rows()
    }
    fn entry_controller_this_turn(&self, source: ObjectRef) -> Option<Player> {
        self.world.entry_controller_this_turn(source)
    }
    fn another_permanent_of_subtype_entered(
        &self,
        player: Player,
        source: ObjectRef,
        subtype: &str,
    ) -> bool {
        self.world
            .another_permanent_of_subtype_entered(player, source, subtype)
    }
    fn lands_entered_this_turn(&self, player: Player) -> u64 {
        self.world.lands_entered_this_turn(player)
    }
    fn counter_placements_this_turn(&self) -> &counter_placement_history::Rows {
        self.world.counter_placements_this_turn()
    }
    fn named_counter_rows(&self) -> &[live_counters::NamedCounterRow] {
        self.world.named_counter_rows()
    }
    fn any_creature_has_counter(&self, counter: CounterKind) -> bool {
        if let Some(found) = self
            .creature_counter_presence
            .borrow()
            .iter()
            .find_map(|&(kind, found)| (kind == counter).then_some(found))
        {
            return found;
        }
        // The query wraps the same earlier-layer types and counters. Preserve
        // the underlying borrow's cache in scoped as well as standalone reads.
        let found = self.world.any_creature_has_counter(counter);
        self.creature_counter_presence
            .borrow_mut()
            .push((counter, found));
        found
    }
    fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        self.world.counter_amounts(id)
    }
    fn life(&self, player: Player) -> i128 {
        self.world.life(player)
    }
    fn unspent_mana(&self, player: Player) -> u128 {
        self.world.unspent_mana(player)
    }
    fn life_gained_amount(&self, player: Player) -> u128 {
        self.world.life_gained_amount(player)
    }
    fn damage_turn(&self, player: Player) -> turn_facts::PlayerDamageTurn<'_> {
        self.world.damage_turn(player)
    }
    fn player_damage_history(&self) -> &[PlayerDamageHistoryView] {
        self.world.player_damage_history()
    }
    fn life_lost_amount(&self, player: Player) -> u128 {
        self.world.life_lost_amount(player)
    }
    fn attacking(&self, id: CardId) -> bool {
        if matches!(
            self.world.layer_owner(),
            Some(ability_evaluation::LayerOwner::Board(_))
        ) {
            self.attacker_row(id).is_some()
        } else {
            self.world.attacking(id)
        }
    }
    fn attacker_row(&self, id: CardId) -> Option<&Attacker> {
        ability_evaluation::query_attacker(self.game, id, &self.attackers)
    }
    fn printed_mana_abilities_available(&self, id: CardId) -> bool {
        self.object(id).zone != Zone::Battlefield
            || self
                .evaluation
                .as_ref()
                .is_none_or(|v| v.result.objects[id as usize].printed_mana)
    }
    fn printed_abilities_available(&self, id: CardId) -> bool {
        self.object(id).zone != Zone::Battlefield
            || self
                .evaluation
                .as_ref()
                .is_none_or(|v| v.result.objects[id as usize].printed)
    }
}
