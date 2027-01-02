//! Typed earlier-layer changes over borrowed actual or speculative object worlds.
use super::ability_world::CharacteristicWorld;
use super::*;
// Keep the layer fixtures and authored cards on the same type.
pub use crate::cards::AnimationTypeMode;
use crate::cards::{
    AnimationCreatureTypes, AnimationDuration, AnimationSpec, AttachedCharacteristics,
    BasicLandType, CREATURE_KIND, CharacteristicAddition, ENCHANTMENT_KIND, PermanentForm,
    SourceCreatureForm, StaticAbilityFragment, nonland_permanent,
};
use std::rc::Rc;

// Count projected type changes and ability timestamp rows independently
// of the global work limit so small tests catch repeated scans.
#[cfg(feature = "test-support")]
thread_local! {
    static NAMED_TYPE_CONDITION_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TYPE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LOYALTY_TIMELINE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LOYALTY_KIND_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CHARACTERISTIC_RELATION_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CHARACTERISTIC_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ENCHANTMENT_THRESHOLD_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ANIMATION_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LEGENDARY_GRANT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[inline]
pub(super) fn type_reads(_n: usize) {
    #[cfg(feature = "test-support")]
    TYPE_READS.set(TYPE_READS.get().saturating_add(_n));
}
#[inline]
pub(super) fn characteristic_relation_rows(_n: usize) {
    #[cfg(feature = "test-support")]
    CHARACTERISTIC_RELATION_ROWS.set(CHARACTERISTIC_RELATION_ROWS.get().saturating_add(_n));
}
#[inline]
pub(super) fn animation_reads(_n: usize) {
    #[cfg(feature = "test-support")]
    ANIMATION_READS.set(ANIMATION_READS.get().saturating_add(_n));
}
#[cfg(feature = "test-support")]
impl Game {
    pub fn take_named_type_condition_rows() -> usize {
        NAMED_TYPE_CONDITION_ROWS.replace(0)
    }

    pub fn take_animation_reads() -> usize {
        ANIMATION_READS.replace(0)
    }

    pub fn take_loyalty_timeline_rows() -> usize {
        LOYALTY_TIMELINE_ROWS.replace(0)
    }

    pub fn take_loyalty_kind_provider_rows() -> usize {
        LOYALTY_KIND_PROVIDER_ROWS.replace(0)
    }

    pub fn take_characteristic_relation_rows() -> usize {
        CHARACTERISTIC_RELATION_ROWS.replace(0)
    }

    pub fn take_characteristic_provider_rows() -> usize {
        CHARACTERISTIC_PROVIDER_ROWS.replace(0)
    }

    pub fn take_enchantment_threshold_rows() -> usize {
        ENCHANTMENT_THRESHOLD_ROWS.replace(0)
    }

    pub fn take_type_reads() -> usize {
        TYPE_READS.replace(0)
    }

    pub fn take_legendary_grant_rows() -> usize {
        LEGENDARY_GRANT_ROWS.replace(0)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AnimationView {
    pub object: ObjectRef,
    pub timestamp: u64,
    pub artifact: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub land: bool,
    #[serde(skip_serializing_if = "is_false")]
    /// Preserve existing card types; artifact may still be added independently.
    pub preserve_card_types: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub creature_only: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub legendary: bool,
    /// Replace all card types/subtypes with Artifact — Food, without removing abilities.
    #[serde(skip_serializing_if = "is_false")]
    pub food_only: bool,
    /// Set artifact card type, retaining instant/sorcery types per CR205.1a.
    #[serde(skip_serializing_if = "is_false")]
    pub artifact_noncreature: bool,
    /// The name and Equipment subtype of a resolved artifact-only form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equipment_name: Option<&'static str>,
    #[serde(skip_serializing_if = "is_false")]
    pub loses_equipment: bool,
    /// A name set by this exact noncopying continuous effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<&'static str>,
    /// Remove only creature type for the duration of this reconfigure attachment.
    #[serde(skip_serializing_if = "is_false")]
    pub reconfigured: bool,
    /// Set enchantment card type, retaining instant/sorcery types per CR205.1a.
    #[serde(skip_serializing_if = "is_false")]
    pub enchantment_noncreature: bool,
    /// Card types added at this effect's timestamp.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub additional_card_types: u16,
    pub colors: Option<u8>,
    /// Colors added to the colors the object has at this effect's timestamp.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub additional_colors: u8,
    pub creature_types: Option<&'static [&'static str]>,
    pub all_creature_types: bool,
    /// This row adds named creature types instead of replacing them.
    #[serde(skip_serializing_if = "is_false")]
    pub additional_creature_types: bool,
    pub base: Option<(i128, i128)>,
    #[serde(skip_serializing_if = "is_false")]
    pub mana_value_base: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_except_subtype: Option<&'static str>,
    pub keywords: Keywords,
    pub expires_turn: Option<u32>,
    /// Expire at the beginning of this player's next actual turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_next_turn_of: Option<Player>,
    /// The animation ends at this exact permanent's first actual untap or departure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub while_source_tapped: Option<ObjectRef>,
    /// A continuous duration that ends when the exact source leaves or phases out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub while_source_on_battlefield: Option<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !value
}
fn is_zero_u16(value: &u16) -> bool {
    *value == 0
}

#[derive(Clone, Copy)]
enum AnimationLimit {
    AsSpecified,
    NextTurn(Player),
    WhileSourceTapped(ObjectRef),
    WhileSourceOnBattlefield(ObjectRef),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn aura_effects<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Vec<(u64, &'static AttachedCharacteristics)> {
    map_aura_effects(world, id, |spec, _| spec)
}

fn map_aura_effects<W: CharacteristicWorld + ?Sized, T>(
    world: &W,
    id: CardId,
    map: impl Fn(&'static AttachedCharacteristics, TextChanges) -> T,
) -> Vec<(u64, T)> {
    attached_effects(
        world,
        id,
        |source, _, group| entry_modes::group_enabled(world, source, group),
        |fragment, words| match fragment {
            StaticAbilityFragment::AttachedCharacteristics(spec) => Some(map(spec, words)),
            _ => None,
        },
    )
}

fn attached_effects<W: CharacteristicWorld + ?Sized, T>(
    world: &W,
    id: CardId,
    available: impl Fn(ObjectRef, usize, &crate::cards::StaticAbilityGroup) -> bool,
    select: impl Fn(&StaticAbilityFragment, TextChanges) -> Option<T>,
) -> Vec<(u64, T)> {
    let target = world.object(id);
    if target.zone != Zone::Battlefield {
        return Vec::new();
    }
    let mut effects = Vec::new();
    for reference in ability_evaluation::characteristic_attachments(world, world.reference(id)) {
        let object = world.object(reference.card);
        for (index, group) in object.card.static_ability_groups().iter().enumerate() {
            if !available(reference, index, group) {
                continue;
            }
            for fragment in group.fragments {
                if let Some(spec) = select(fragment, object.text_changes) {
                    let timestamp = ability_evaluation::provider_time(world, reference)
                        .or_rollback("registered characteristic provider");
                    effects.push((timestamp, spec));
                }
            }
        }
    }
    effects
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn animations<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> impl Iterator<Item = &AnimationView> {
    (world.object(id).zone == Zone::Battlefield)
        .then(|| world.reference(id))
        .into_iter()
        .flat_map(move |recipient| ability_evaluation::animation_rows(world, recipient))
        .filter(move |row| animation_conditions_hold(world, row))
}

fn animation_conditions_hold<W: CharacteristicWorld + ?Sized>(
    world: &W,
    row: &AnimationView,
) -> bool {
    (!row.reconfigured
        || world
            .object(row.object.card)
            .attached_to
            .is_some_and(|host| world.attachment_link(row.object, host)))
        && row.while_source_on_battlefield.is_none_or(|source| {
            world.reference(source.card) == source
                && world.object(source.card).zone == Zone::Battlefield
        })
        && row.while_source_tapped.is_none_or(|source| {
            let object = world.object(source.card);
            world.reference(source.card) == source
                && object.zone == Zone::Battlefield
                && object.tapped
        })
}

pub(super) fn has_equipment_form<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    animations(world, id).any(|row| row.equipment_name.is_some())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn grants_legendary<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    if world.object(id).zone != Zone::Battlefield
        || (!world.has_attachment_sources()
            && world.roles().is_none_or(|r| r.animations.is_empty()))
    {
        return false;
    }
    let subject = world.reference(id);
    ability_evaluation::legendary_grant(world, subject)
        .unwrap_or_else(|| legendary_recipients(world).any(|recipient| recipient == subject))
}

pub(super) fn legendary_grant_recipients<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> linear::IdSet {
    let mut set = linear::IdSet::default();
    for recipient in legendary_recipients(world) {
        set.insert(linear::identity(Some(recipient)));
    }
    set
}

/// Use exact recipient and duration facts for both resolved changes and layer-four Auras.
fn legendary_recipients<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> impl Iterator<Item = ObjectRef> + '_ {
    let read = || {
        legality_work::charge(1);
        #[cfg(feature = "test-support")]
        LEGENDARY_GRANT_ROWS.set(LEGENDARY_GRANT_ROWS.get().saturating_add(1));
    };
    let animated = world
        .roles()
        .into_iter()
        .flat_map(|roles| &roles.animations)
        .filter_map(move |row| {
            read();
            (row.legendary
                && world.object(row.object.card).zone == Zone::Battlefield
                && world.reference(row.object.card) == row.object
                && animation_conditions_hold(world, row))
            .then_some(row.object)
        });
    let enchanted = world.attachment_sources().iter().filter_map(move |&id| {
        read();
        let aura = world.object(id);
        let target = aura.attached_to?;
        (aura.zone == Zone::Battlefield
            && aura.card.static_ability_groups().iter().any(|group| {
                group.first_layer == crate::cards::AbilityLayer::Type
                    && group.fragments.iter().any(|fragment| {
                        matches!(fragment, StaticAbilityFragment::AttachedLegendary)
                    })
            })
            && world.kinds(id) & 1 == 0)
            .then_some(target)
    });
    animated.chain(enchanted)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn source_type_forms<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> impl Iterator<Item = (&SourceLinkedEffectView, u16, SubtypeChange)> {
    let recipient = world.reference(id);
    ability_evaluation::source_linked_characteristics(world, recipient).filter_map(move |row| {
        let (kinds, change) = match row.kind {
            SourceLinkedEffectKind::LandUntilControllerNextTurn => (2, SubtypeChange::LandOnly),
            kind if kind.grants_treasure_mana() => (16, SubtypeChange::TreasureOnly),
            _ => return None,
        };
        source_linked_effects::active(world, row).then_some((row, kinds, change))
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct SourceCreatureChange {
    timestamp: u64,
    kinds: u16,
    additive: bool,
    subtypes: Option<SubtypeChange>,
}

pub(super) fn controlled_battlefield_name_count<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    name: &'static str,
) -> usize {
    if matches!(
        world.layer_owner(),
        Some(ability_evaluation::LayerOwner::Cast { .. })
    ) {
        // The exact cast departure cannot change which battlefield permanents share this name.
        let board = world.game();
        return ability_evaluation::during_visit(board, || {
            count_controlled_battlefield_name(board, player, name)
        });
    }
    count_controlled_battlefield_name(world, player, name)
}

fn count_controlled_battlefield_name<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    name: &'static str,
) -> usize {
    ability_evaluation::filtered_count(
        world,
        crate::cards::CountFilter::controlled(0),
        player,
        Some(name),
        || {
            (0..world.game().state.objects.len())
                .map(|index| index as CardId)
                .filter(|&id| {
                    legality_work::charge(1);
                    #[cfg(feature = "test-support")]
                    NAMED_TYPE_CONDITION_ROWS
                        .set(NAMED_TYPE_CONDITION_ROWS.get().saturating_add(1));
                    let candidate = world.object(id);
                    candidate.zone == Zone::Battlefield
                        && candidate.controller == player
                        && crate::card_names::same_name(world.name(id), name)
                })
                .count()
        },
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn source_conditional_creature<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<SourceCreatureChange> {
    let object = world.object(id);
    if object.zone != Zone::Battlefield {
        return None;
    }
    world.roles()?;
    let source = world.reference(id);
    let (kinds, additive, subtypes) =
        object
            .card
            .static_ability_groups()
            .iter()
            .find_map(|group| {
                group
                    .fragments
                    .iter()
                    .find_map(|fragment| match *fragment {
                        StaticAbilityFragment::SourceAdditionalCreature { subtypes, .. } => {
                            let change =
                                (!subtypes.is_empty()).then_some(SubtypeChange::Add(subtypes));
                            Some((1, true, change))
                        }
                        StaticAbilityFragment::SourceAdditionalCardTypes(kinds) => {
                            Some((kinds, true, None))
                        }
                        StaticAbilityFragment::SourceArtifactCreatureWhileControlNamed {
                            name,
                            minimum,
                        } if world.controlled_battlefield_name_count(object.controller, name)
                            >= usize::from(minimum) =>
                        {
                            Some((17, true, None))
                        }
                        StaticAbilityFragment::SourceCounterCreature {
                            own_turn,
                            kind,
                            minimum,
                            form,
                            subtypes,
                            ..
                        } if (!own_turn || object.controller == world.game().state.active)
                            && world.counter_count(id, kind) >= minimum =>
                        {
                            let (kinds, additive) = match form {
                                SourceCreatureForm::Creature => (1, false),
                                SourceCreatureForm::ArtifactCreature => (17, true),
                                SourceCreatureForm::AddCreature => (1, true),
                            };
                            let change = (!additive || !subtypes.is_empty())
                                .then_some(SubtypeChange::Named(subtypes, !additive));
                            Some((kinds, additive, change))
                        }
                        StaticAbilityFragment::SourceCelebrationCreatureForm {
                            subtypes, ..
                        } if world.celebrating(object.controller) => {
                            let change = (!subtypes.is_empty())
                                .then_some(SubtypeChange::Named(subtypes, false));
                            Some((0, true, change))
                        }
                        StaticAbilityFragment::SourceControllerTurnCreatureTypes(types)
                            if object.controller == world.game().state.active =>
                        {
                            Some((0, true, Some(SubtypeChange::Named(types, false))))
                        }
                        StaticAbilityFragment::SourceTappedCreatureTypes(types)
                            if object.tapped =>
                        {
                            Some((0, true, Some(SubtypeChange::Named(types, false))))
                        }
                        StaticAbilityFragment::SourceOffTurnCreature
                            if object.controller != world.game().state.active =>
                        {
                            Some((17, true, None))
                        }
                        _ => None,
                    })
                    .filter(|_| entry_modes::group_enabled(world, source, group))
            })?;
    let timestamp = ability_evaluation::provider_time(world, source)?;
    Some(SourceCreatureChange {
        timestamp,
        kinds,
        additive,
        subtypes,
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn remove_creature_timestamp<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<u64> {
    let object = world.object(id);
    if object.zone != Zone::Battlefield {
        return None;
    }
    world.roles()?;
    let source = world.reference(id);
    // Layer-six ability loss cannot retroactively disable a layer-four effect.
    let impending = object.cast_marker == Some(CastMarker::Impending)
        && object.card.impending_spec().is_some()
        && world.counter_count(id, CounterKind::Time) > 0;
    if !impending && !object.card.static_ability_groups().iter().any(|group| {
        group.fragments.iter().any(|fragment| {
            matches!(*fragment, StaticAbilityFragment::SourceNoncreatureBelowDevotion { colors, minimum }
                if stat_values::devotion_in_world(world, object.controller, object.text_changes.colors(colors)) < u64::from(minimum))
        }) && entry_modes::group_enabled(world, source, group)
    }) {
        return None;
    }
    ability_evaluation::provider_time(world, source)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum LandKindEvent {
    Presence(bool),
    AddSubtype(crate::cards::BasicLandType),
}

/// Keep the land type and its subtype from a single effect at the same point in layer four.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn land_kind_events<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Vec<(u64, LandKindEvent)> {
    let object = world.object(id);
    let (mut kinds, changes) = kind_timeline(
        world,
        id,
        original_kinds(world, id, object),
        TypeDetail::LandEvents,
    );
    changes
        .into_iter()
        .flat_map(|(timestamp, change)| {
            let was_land = kinds & 2 != 0;
            let subtype = match change {
                CardTypeChange::CreatureLand(kind) if kinds & 1 != 0 => {
                    Some((timestamp, LandKindEvent::AddSubtype(kind)))
                }
                _ => None,
            };
            kinds = change.apply(kinds);
            let is_land = kinds & 2 != 0;
            let presence =
                (was_land != is_land).then_some((timestamp, LandKindEvent::Presence(is_land)));
            [presence, subtype].into_iter().flatten()
        })
        .collect()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub(super) fn kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    object: &Object,
) -> u16 {
    kinds_for_layers(world, id, object, true)
}

/// Evaluate the Creature bit through layer four. Independent additions of
/// artifact and land cannot change this bit or the planeswalker condition in
/// the one type-changing rule that reads another card type.
pub(super) fn creature_kind<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    creature_related_kinds(world, id) & 1 != 0
}

pub(super) fn creature_related_kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> u16 {
    kinds_for_layers(world, id, world.object(id), false)
}

fn kinds_for_layers<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    object: &Object,
    all_kinds: bool,
) -> u16 {
    let mut result = original_kinds(world, id, object);
    if object.zone != Zone::Battlefield {
        if !all_kinds
            || world
                .roles()
                .is_none_or(|roles| roles.characteristic_sources.is_empty())
        {
            return result;
        }
        return match object.zone {
            Zone::Stack => add_nonland_permanent_artifact(world, object.controller, result),
            Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Exile | Zone::Command
                if object.is_card() =>
            {
                add_nonland_permanent_artifact(world, object.owner, result)
            }
            _ => result,
        };
    }
    if world.roles().is_none_or(|r| {
        r.characteristic_sources.is_empty()
            && r.animations.is_empty()
            && source_conditional_creature(world, id).is_none_or(|change| change.kinds == 0)
            && remove_creature_timestamp(world, id).is_none()
            && source_type_forms(world, id).next().is_none()
    }) {
        if world.game().state.crew.is_some()
            && ability_evaluation::crewed(world.game(), world.reference(id))
        {
            result |= 17;
        }
        return result;
    }
    changed_kinds(world, id, result, all_kinds)
}
pub(super) fn original_kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    object: &Object,
) -> u16 {
    // CR406.3a: permission to look at a face-down exiled card does not
    // give that card characteristics in exile.
    if object.zone == Zone::Exile && world.game().exiled_face_down(world.reference(id)) {
        return 0;
    }
    let definition = if object.zone == Zone::Stack {
        world.game().effective_spell_card(id)
    } else {
        object.card
    };
    // An absent recipe has neither exceptions nor overrides. Use the effective
    // definition directly, including the selected face on the stack.
    let Some(mut recipe) = world.stored_recipe(id) else {
        return definition.kind_mask();
    };
    if recipe.exceptions != CopyExceptions::NONE || recipe.overrides.is_some() {
        if object.zone == Zone::Stack {
            recipe.definition = definition;
        }
        return recipe.kinds();
    }
    definition.kind_mask()
}

/// Providers are shared by all recipients of a single immutable world.
/// Keep the timelines ordered so a type query can skip repeated grants.
#[derive(Default)]
pub(super) struct TypeProviders {
    loyalty: Vec<u64>,
    pub(super) land_setters: Vec<(ObjectRef, u64, BasicLandType)>,
    land_grants: Vec<(ObjectRef, u64, LandGrant)>,
    land_grant_times: std::cell::OnceCell<Box<LandGrantTimes>>,
    food: Vec<(u64, CardId)>,
    controlled: [ControlledTypes; 2],
    enchantment_animation: std::cell::OnceCell<[EnchantmentAnimation; 2]>,
}

#[derive(Clone, Copy)]
enum LandGrant {
    ControlledAll(Player),
    AttachedAll(ObjectRef),
    Global(BasicLandType),
}

#[derive(Default)]
struct LandGrantTimes {
    controlled: [Vec<u64>; 2],
    attached: linear::IdMap<Vec<u64>>,
    global: [Vec<u64>; 5],
}

#[derive(Default)]
struct ControlledTypes {
    artifact_food: bool,
    all_colors: Vec<(ObjectRef, u64)>,
    latest_color_time: std::cell::OnceCell<Option<u64>>,
    creature_lands: Vec<(u64, CardTypeChange)>,
    nonland_artifacts: Vec<(u64, CardTypeChange)>,
    artifact_lands: Vec<(u64, CardTypeChange)>,
    enchantment_animators: Vec<(u64, ObjectRef, u16)>,
}

#[derive(Default)]
struct EnchantmentAnimation {
    /// Ordered by the timestamp at which each provider can begin applying in layer four.
    types: Vec<(u64, ObjectRef)>,
    /// The newest two distinct sources at their unmodified layer-7b timestamps.
    bases: [Option<(u64, ObjectRef)>; 2],
}

impl EnchantmentAnimation {
    fn other_source_after(&self, recipient: ObjectRef, start: u64) -> Option<u64> {
        let position = self.types.partition_point(|&(time, _)| {
            legality_work::charge(1);
            time < start
        });
        self.types[position..]
            .iter()
            .take(2)
            .find_map(|&(time, source)| (source != recipient).then_some(time))
    }

    fn base_time(&self, recipient: ObjectRef) -> Option<u64> {
        self.bases
            .into_iter()
            .flatten()
            .find_map(|(time, source)| (source != recipient).then_some(time))
    }
}

impl TypeProviders {
    fn enchantment_animation<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
    ) -> Option<&EnchantmentAnimation> {
        if self.controlled[controller.index()]
            .enchantment_animators
            .is_empty()
        {
            return None;
        }
        Some(
            &self.enchantment_animation.get_or_init(|| {
                let mut enchantment_times = [Vec::new(), Vec::new()];
                for id in 0..world.game().state.objects.len() {
                    legality_work::charge(1);
                    #[cfg(feature = "test-support")]
                    ENCHANTMENT_THRESHOLD_ROWS
                        .set(ENCHANTMENT_THRESHOLD_ROWS.get().saturating_add(1));
                    let id = id as CardId;
                    let object = world.object(id);
                    if object.zone != Zone::Battlefield
                        || world.prospective_entrant() == Some(id)
                        || self.controlled[object.controller.index()]
                            .enchantment_animators
                            .is_empty()
                    {
                        continue;
                    }
                    let EarlyTypeTimeline {
                        kinds: initial,
                        changes,
                        ..
                    } = early_type_timeline(world, id, original_kinds(world, id, object), || {
                        Some(self.loyalty.as_slice())
                    });
                    if let Some(time) = kind_scope_timestamp(initial, &changes, ENCHANTMENT_KIND) {
                        enchantment_times[object.controller.index()].push(time);
                    }
                }

                std::array::from_fn(|seat| {
                    let mut animation = EnchantmentAnimation::default();
                    let enchantments = &mut enchantment_times[seat];
                    linear::order(enchantments, |&time| u128::from(time));
                    let mut bases = Vec::new();
                    for &(time, source, minimum) in &self.controlled[seat].enchantment_animators {
                        let threshold = if minimum == 0 {
                            0
                        } else if let Some(&threshold) = enchantments.get(usize::from(minimum) - 1)
                        {
                            threshold
                        } else {
                            continue;
                        };
                        animation.types.push((time.max(threshold), source));
                        bases.push((time, source));
                    }
                    linear::order(&mut animation.types, |&(time, _)| u128::from(time));
                    linear::order(&mut bases, |&(time, _)| u128::from(time));
                    for (slot, source) in animation.bases.iter_mut().zip(bases.into_iter().rev()) {
                        *slot = Some(source);
                    }
                    animation
                })
            })[controller.index()],
        )
    }
    pub(super) fn artifact_food(&self, controller: Player) -> bool {
        self.controlled[controller.index()].artifact_food
    }
    /// A land type setter removes the provider's printed ability in layer four.
    /// Ability loss in a later layer does not undo this grant. Index the surviving
    /// providers once per immutable world, including during mana projections.
    pub(super) fn land_type_grants<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        recipient: ObjectRef,
        after: Option<u64>,
        mut apply: impl FnMut(u64, Option<BasicLandType>),
    ) {
        if self.land_grants.is_empty() {
            return;
        }
        let times = self.land_grant_times.get_or_init(|| {
            let mut result = Box::<LandGrantTimes>::default();
            let mut replaced = linear::IdSet::default();
            if let Some(roles) = world.roles() {
                for row in &roles.basic_land_types {
                    if row.replaces_printed(world) {
                        replaced.insert(row.recipient.card);
                    }
                }
            }
            for &(source, time, grant) in legality_work::rows(&self.land_grants) {
                if replaced.contains(source.card)
                    || (!self.land_setters.is_empty()
                        && subtypes::is_nonbasic_land(world, source.card))
                {
                    continue;
                }
                match grant {
                    LandGrant::ControlledAll(seat) => result.controlled[seat.index()].push(time),
                    LandGrant::AttachedAll(target) => {
                        if !creature_kind(world, source.card) {
                            result
                                .attached
                                .entry(linear::identity(Some(target)))
                                .push(time);
                        }
                    }
                    LandGrant::Global(kind) => result.global[kind.index()].push(time),
                }
            }
            result
        });
        // Identical additions have no further effect until a land setter or
        // subtype removal clears them. Only the first surviving timestamp matters.
        let mut first = |grants: &[u64], kind| {
            let start = after.map_or(0, |cutoff| {
                grants.partition_point(|&time| {
                    legality_work::charge(1);
                    time <= cutoff
                })
            });
            if let Some(&time) = grants.get(start) {
                apply(time, kind);
            }
        };
        first(
            &times.controlled[world.object(recipient.card).controller.index()],
            None,
        );
        if let Some(attached) = times.attached.get(linear::identity(Some(recipient))) {
            first(attached, None);
        }
        for kind in BasicLandType::ALL {
            first(&times.global[kind.index()], Some(kind));
        }
    }
    fn nonland_color_time<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
    ) -> Option<u64> {
        let recipient = world.object(id);
        let group = &self.controlled[recipient.controller.index()];
        if group.all_colors.is_empty()
            || recipient.zone != Zone::Battlefield
            || world.kinds(id) & 2 != 0
        {
            return None;
        }
        // A nonbasic-land setter can remove this ability from its source.
        // At least one setter survives any mutual dependency among setters.
        *group.latest_color_time.get_or_init(|| {
            legality_work::rows(&group.all_colors)
                .iter()
                .filter(|(source, _)| {
                    self.land_setters.is_empty() || !subtypes::is_nonbasic_land(world, source.card)
                })
                .map(|&(_, time)| time)
                .max()
        })
    }
    fn food_time(&self, id: CardId) -> Option<u64> {
        // Only the newest provider can be excluded by "other".
        self.food
            .iter()
            .rev()
            .take(2)
            .find_map(|&(time, source)| (source != id).then_some(time))
    }
}

pub(super) fn type_providers<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<TypeProviders>> {
    let rows = &world.roles()?.characteristic_sources;
    if rows.is_empty() {
        return None;
    }
    Some(ability_evaluation::type_providers(world, || {
        use StaticAbilityFragment as F;
        let mut providers = TypeProviders::default();
        for &source in rows {
            #[cfg(feature = "test-support")]
            {
                LOYALTY_KIND_PROVIDER_ROWS.set(LOYALTY_KIND_PROVIDER_ROWS.get().saturating_add(1));
                CHARACTERISTIC_PROVIDER_ROWS
                    .set(CHARACTERISTIC_PROVIDER_ROWS.get().saturating_add(1));
            }
            let object = world.object(source.card);
            if object.zone != Zone::Battlefield || world.reference(source.card) != source {
                continue;
            }
            let time =
                std::cell::LazyCell::new(|| ability_evaluation::provider_time(world, source));
            let controller = &mut providers.controlled[object.controller.index()];
            // These effects start before ability loss in layer six.
            let groups = object.card.static_ability_groups();
            legality_work::charge(groups.len());
            let mut has_setter = false;
            let mut has_enchantment_animator = false;
            for group in groups {
                let enabled =
                    std::cell::LazyCell::new(|| entry_modes::group_enabled(world, source, group));
                legality_work::charge(group.fragments.len());
                for &fragment in group.fragments {
                    let (list, change) = match fragment {
                        F::ControlledArtifactFood(_) if *enabled => {
                            controller.artifact_food = true;
                            continue;
                        }
                        F::NonbasicLandTypeWhileCounter { kind, counter }
                            if !has_setter
                                && *enabled
                                && world.counter_count(source.card, counter) != 0 =>
                        {
                            if let Some(time) = *time {
                                providers.land_setters.push((
                                    source,
                                    time,
                                    object.text_changes.land_type(kind),
                                ));
                            }
                            has_setter = true;
                            continue;
                        }
                        F::ControlledNonlandAllColors if *enabled => {
                            if let Some(time) = *time {
                                controller.all_colors.push((source, time));
                            }
                            continue;
                        }
                        F::ControlledLandsAllBasicTypes if *enabled => {
                            if let Some(time) = *time {
                                providers.land_grants.push((
                                    source,
                                    time,
                                    LandGrant::ControlledAll(object.controller),
                                ));
                            }
                            continue;
                        }
                        F::AttachedLandAllBasicTypes if *enabled => {
                            if let Some(target) = object.attached_to
                                && world.attachment_link(source, target)
                                && let Some(time) = *time
                            {
                                providers.land_grants.push((
                                    source,
                                    time,
                                    LandGrant::AttachedAll(target),
                                ));
                            }
                            continue;
                        }
                        F::AllLandsGainBasicType(kind) if *enabled => {
                            if let Some(time) = *time {
                                providers.land_grants.push((
                                    source,
                                    time,
                                    LandGrant::Global(object.text_changes.land_type(kind)),
                                ));
                            }
                            continue;
                        }
                        F::LoyaltyPlaneswalkerCreature if *enabled => {
                            providers.loyalty.push(
                                (*time).or_rollback("continuous type effect needs a timestamp"),
                            );
                            continue;
                        }
                        F::OtherNonAuraEnchantmentsBecomeCreatures { minimum }
                            if !has_enchantment_animator && *enabled =>
                        {
                            if let Some(time) = *time {
                                controller
                                    .enchantment_animators
                                    .push((time, source, minimum));
                            }
                            has_enchantment_animator = true;
                            continue;
                        }
                        F::OtherCreaturesFood(_) if *enabled => {
                            if let Some(time) = *time {
                                providers.food.push((time, source.card));
                            }
                            continue;
                        }
                        F::ControlledNontokenCreaturesGainLandType(kind) if *enabled => (
                            &mut controller.creature_lands,
                            CardTypeChange::CreatureLand(object.text_changes.land_type(kind)),
                        ),
                        F::ControlledNonlandPermanentsAreArtifacts if *enabled => (
                            &mut controller.nonland_artifacts,
                            CardTypeChange::NonlandPermanentArtifact,
                        ),
                        F::ControlledNontokenArtifactsAreLands if *enabled => {
                            (&mut controller.artifact_lands, CardTypeChange::ArtifactLand)
                        }
                        _ => continue,
                    };
                    if let Some(time) = *time {
                        list.push((time, change));
                    }
                }
            }
        }
        linear::order(&mut providers.land_grants, |&(_, time, _)| u128::from(time));
        linear::order(&mut providers.loyalty, |&time| u128::from(time));
        providers.loyalty.dedup();
        linear::order(&mut providers.food, |&(time, id)| {
            (u128::from(time) << 32) | u128::from(id)
        });
        providers.food.dedup();
        for group in &mut providers.controlled {
            for list in [
                &mut group.creature_lands,
                &mut group.nonland_artifacts,
                &mut group.artifact_lands,
            ] {
                linear::order(list, |row| u128::from(row.0));
            }
        }
        providers
    }))
}

/// For the card-type bits an identical addition only matters once between
/// local changes. Keep the first provider at or after each change, including
/// ties (local changes go first). Each search probes at most usize::BITS + 1
/// entries. Charge each probe, even when there is no later addition.
fn type_grants(
    providers: &[(u64, CardTypeChange)],
    changes: &[(u64, CardTypeChange)],
) -> Vec<(u64, CardTypeChange)> {
    let Some(&first) = providers.first() else {
        return Vec::new();
    };
    let mut grants = vec![first];
    let mut last = first.0;
    if providers.len() > 1 {
        for &(start, _) in legality_work::rows(changes) {
            if start <= last {
                continue;
            }
            let next = providers.partition_point(|&(time, _)| {
                legality_work::charge(1);
                time < start
            });
            let Some(&grant) = providers.get(next) else {
                break;
            };
            last = grant.0;
            grants.push(grant);
        }
    }
    grants
}

/// Layer-four Aura membership has no dependency on gaining the creature type.
fn is_layer_four_aura<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    returned_auras::row(world, id).is_some()
        || subtypes::token_recipe_has_subtype(world.recipe(id), "Aura")
}

pub(super) fn add_nonland_permanent_artifact<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    kinds: u16,
) -> u16 {
    if kinds & 16 == 0
        && nonland_permanent(kinds)
        && type_providers(world).is_some_and(|providers| {
            !providers.controlled[controller.index()]
                .nonland_artifacts
                .is_empty()
        })
    {
        kinds | 16
    } else {
        kinds
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
enum CardTypeChange {
    Add(u16),
    Set(u16),
    Remove(u16),
    CreatureWithoutPlaneswalker,
    LoyaltyPlaneswalkerCreature,
    NonlandPermanentArtifact,
    ArtifactLand,
    CreatureLand(crate::cards::BasicLandType),
}

impl CardTypeChange {
    fn apply(self, kinds: u16) -> u16 {
        match self {
            Self::Add(mask) => kinds | mask,
            Self::Set(mask) => mask,
            Self::Remove(mask) => kinds & !mask,
            Self::NonlandPermanentArtifact if nonland_permanent(kinds) => kinds | 16,
            Self::NonlandPermanentArtifact => kinds,
            Self::ArtifactLand if kinds & 16 != 0 => kinds | 2,
            Self::ArtifactLand => kinds,
            Self::CreatureLand(_) if kinds & 1 != 0 => kinds | 2,
            Self::CreatureLand(_) => kinds,
            Self::CreatureWithoutPlaneswalker => (kinds | 1) & !64,
            Self::LoyaltyPlaneswalkerCreature => {
                if kinds & 64 != 0 {
                    1
                } else {
                    kinds
                }
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeDetail {
    Creature,
    Kinds,
    LandEvents,
}

impl TypeDetail {
    fn kinds(all: bool) -> Self {
        if all { Self::Kinds } else { Self::Creature }
    }
}

struct EarlyTypeTimeline {
    kinds: u16,
    changes: Vec<(u64, CardTypeChange)>,
    auras: Vec<(u64, &'static AttachedCharacteristics)>,
    vehicle_auras: Vec<u64>,
    conditional_creature: Option<SourceCreatureChange>,
}

/// Enchantment membership is settled by local changes and loyalty conversion.
/// The later providers can add Creature, Artifact and Land without changing
/// that membership, so their thresholds can read this earlier timeline.
fn early_type_timeline<'a, W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    mut result: u16,
    loyalty_providers: impl FnOnce() -> Option<&'a [u64]>,
) -> EarlyTypeTimeline {
    let auras = aura_effects(world, id);
    let mut vehicle_auras = Vec::new();
    let mut changes: Vec<_> = auras
        .iter()
        .copied()
        .filter_map(|(time, spec)| {
            let change = match spec.form {
                PermanentForm::Creature => CardTypeChange::Set(1),
                PermanentForm::Land => CardTypeChange::Set(2),
                PermanentForm::Enchantment => CardTypeChange::Set(32),
                PermanentForm::FoodArtifact | PermanentForm::TreasureArtifact => {
                    CardTypeChange::Set(16)
                }
                PermanentForm::AddCreature => CardTypeChange::Add(1),
                PermanentForm::AddCreatureIfVehicle => {
                    vehicle_auras.push(time);
                    return None;
                }
                PermanentForm::CreatureWithoutPlaneswalker => {
                    CardTypeChange::CreatureWithoutPlaneswalker
                }
                PermanentForm::AddCardTypes(types) => CardTypeChange::Add(types),
                PermanentForm::Preserve
                | PermanentForm::PreserveWithColors
                | PermanentForm::AddCreatureSubtypes
                | PermanentForm::AddCreatureSubtypesAndColors => return None,
            };
            Some((time, change))
        })
        .collect();
    if let Some(timestamp) = remove_creature_timestamp(world, id) {
        changes.push((timestamp, CardTypeChange::Remove(1)));
    }
    let conditional_creature = source_conditional_creature(world, id);
    if let Some(change) = &conditional_creature
        && change.kinds != 0
    {
        let effect = if change.additive {
            CardTypeChange::Add(change.kinds)
        } else {
            CardTypeChange::Set(change.kinds | (result & (4 | 8)))
        };
        changes.push((change.timestamp, effect));
    }
    changes.extend(
        source_type_forms(world, id)
            .map(|(row, kinds, _)| (row.timestamp, CardTypeChange::Set(kinds))),
    );
    for row in animations(world, id) {
        type_reads(1);
        if row.reconfigured {
            changes.push((row.timestamp, CardTypeChange::Remove(1)));
            continue;
        }
        if row.food_only {
            changes.push((row.timestamp, CardTypeChange::Set(16)));
            continue;
        }
        if row.artifact_noncreature || row.enchantment_noncreature || row.creature_only {
            let kind = if row.creature_only {
                1
            } else if row.enchantment_noncreature {
                32
            } else {
                16
            };
            changes.push((
                row.timestamp,
                CardTypeChange::Set(kind | (result & (4 | 8))),
            ));
            continue;
        }
        let added = if row.preserve_card_types {
            if row.artifact { 16 } else { 0 }
        } else if row.artifact {
            17
        } else {
            1
        };
        let added = added | row.additional_card_types | if row.land { 2 } else { 0 };
        if added != 0 {
            changes.push((row.timestamp, CardTypeChange::Add(added)));
        }
    }
    if ability_evaluation::crewed(world.game(), world.reference(id))
        && !animations(world, id).any(|r| r.artifact && !r.preserve_card_types)
    {
        result |= 17;
    }
    linear::order(&mut changes, |c| u128::from(c.0));
    if world.counter_count(id, CounterKind::Loyalty) != 0
        && let Some(loyalty) = loyalty_providers()
    {
        insert_loyalty_type_changes(result, &mut changes, loyalty);
    }
    EarlyTypeTimeline {
        kinds: result,
        changes,
        auras,
        vehicle_auras,
        conditional_creature,
    }
}

// Keep uncommon projection/sort work out of ordinary type queries.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn kind_timeline<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    result: u16,
    detail: TypeDetail,
) -> (u16, Vec<(u64, CardTypeChange)>) {
    let providers = std::cell::LazyCell::new(|| type_providers(world));
    let EarlyTypeTimeline {
        kinds: result,
        mut changes,
        auras,
        vehicle_auras,
        conditional_creature,
    } = early_type_timeline(world, id, result, || {
        providers.as_deref().map(|index| index.loyalty.as_slice())
    });
    if let Some(since) = kind_scope_timestamp(result, &changes, ENCHANTMENT_KIND)
        && let Some(animation) = providers
            .as_deref()
            .and_then(|index| index.enchantment_animation(world, world.object(id).controller))
        && !animation.types.is_empty()
        && !is_layer_four_aura(world, id)
    {
        let recipient = world.reference(id);
        if let Some(time) = animation.other_source_after(recipient, 0) {
            let mut last = time.max(since);
            let mut grants = vec![(last, CardTypeChange::Add(CREATURE_KIND))];
            for &(start, _) in legality_work::rows(&changes) {
                if start <= last {
                    continue;
                }
                let Some(next) = animation.other_source_after(recipient, start) else {
                    break;
                };
                last = next;
                grants.push((last, CardTypeChange::Add(CREATURE_KIND)));
            }
            changes.extend(grants);
            linear::order(&mut changes, |row| u128::from(row.0));
        }
    }
    if !vehicle_auras.is_empty()
        && let Some(vehicle_since) =
            vehicle_since(world, id, result, &changes, &auras, conditional_creature)
    {
        changes.extend(
            vehicle_auras
                .into_iter()
                .map(|time| (time.max(vehicle_since), CardTypeChange::Add(1))),
        );
        linear::order(&mut changes, |row| u128::from(row.0));
    }
    if detail == TypeDetail::Creature {
        return (result, changes);
    }
    let Some(index) = providers.as_deref() else {
        return (result, changes);
    };
    if let Some(timestamp) = index.food_time(id)
        && let Some(creature_since) = kind_scope_timestamp(result, &changes, 1)
    {
        let timestamp = timestamp.max(creature_since);
        let after = changes.partition_point(|change| {
            legality_work::charge(1);
            change.0 <= timestamp
        });
        changes.insert(after, (timestamp, CardTypeChange::Add(16)));
    }
    let recipient = world.object(id);
    if recipient.zone != Zone::Battlefield {
        return (result, changes);
    }
    let controlled = &index.controlled[recipient.controller.index()];
    let nontoken = !world.is_token(id);
    if nontoken && !controlled.creature_lands.is_empty() {
        // Basic-land abilities need every subtype timestamp. For a query
        // about the Land bit alone, all subtypes have the same effect.
        let grants = if detail == TypeDetail::LandEvents {
            legality_work::rows(&controlled.creature_lands).to_vec()
        } else {
            type_grants(&controlled.creature_lands, &changes)
        };
        let (_, times) = first_type_times(result, &changes, 1, grants.iter().map(|g| g.0));
        changes.extend(
            grants
                .into_iter()
                .zip(times)
                .filter_map(|((_, change), at)| Some((at?, change))),
        );
        linear::order(&mut changes, |row| u128::from(row.0));
    }
    // The two artifact effects can change each other's recipients. Preserve
    // their source ordering (CR 613.8b), with artifact additions first at a tie.
    let has_artifacts = !controlled.nonland_artifacts.is_empty();
    let artifact_since = kind_scope_timestamp(result, &changes, 16);
    if has_artifacts && let Some(since) = type_scope_timestamp(result, &changes, nonland_permanent)
    {
        let grants = type_grants(&controlled.nonland_artifacts, &changes);
        changes.extend(
            grants
                .into_iter()
                .map(|(time, change)| (time.max(since), change)),
        );
        linear::order(&mut changes, |row| u128::from(row.0));
    }
    if nontoken
        && (has_artifacts || artifact_since.is_some())
        && !controlled.artifact_lands.is_empty()
    {
        // Include the potential artifact additions above as interval boundaries.
        let grants = type_grants(&controlled.artifact_lands, &changes);
        changes.extend(
            grants
                .into_iter()
                .map(|(time, change)| (time.max(artifact_since.unwrap_or(0)), change)),
        );
        linear::order(&mut changes, |row| u128::from(row.0));
    }
    (result, changes)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn changed_kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    result: u16,
    all_kinds: bool,
) -> u16 {
    let (initial, changes) = kind_timeline(world, id, result, TypeDetail::kinds(all_kinds));
    changes
        .into_iter()
        .fold(initial, |kinds, (_, change)| change.apply(kinds))
}
/// One provider turns the object into a creature, removing planeswalker
/// type. A later provider only becomes relevant after a local type change.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn insert_loyalty_type_changes(
    mut kinds: u16,
    changes: &mut Vec<(u64, CardTypeChange)>,
    providers: &[u64],
) {
    if providers.is_empty() {
        return;
    }
    let mut applied = Vec::new();
    let mut after_local = 0;
    for &(time, change) in changes.iter() {
        if kinds & 64 != 0
            && after_local < time
            && let Some(provider) = first_loyalty_provider_at_or_after(providers, after_local)
            && provider < time
        {
            applied.push((provider, CardTypeChange::LoyaltyPlaneswalkerCreature));
            kinds = CardTypeChange::LoyaltyPlaneswalkerCreature.apply(kinds);
        }
        kinds = change.apply(kinds);
        after_local = time;
    }
    if kinds & 64 != 0
        && let Some(provider) = first_loyalty_provider_at_or_after(providers, after_local)
    {
        applied.push((provider, CardTypeChange::LoyaltyPlaneswalkerCreature));
    }
    if !applied.is_empty() {
        // At equal timestamps all local effects precede loyalty conversions,
        // the same stable tie order as adding the providers before sorting.
        changes.extend(applied);
        linear::order(changes, |row| u128::from(row.0));
    }
}

fn first_loyalty_provider_at_or_after(providers: &[u64], start: u64) -> Option<u64> {
    let first = *providers.first()?;
    loyalty_timeline_probe();
    if first >= start {
        return Some(first);
    }
    let index = providers.partition_point(|&time| {
        loyalty_timeline_probe();
        time < start
    });
    providers.get(index).copied()
}

#[inline]
fn loyalty_timeline_probe() {
    legality_work::charge(1);
    #[cfg(feature = "test-support")]
    LOYALTY_TIMELINE_ROWS.set(LOYALTY_TIMELINE_ROWS.get().saturating_add(1));
}

/// Later layers reuse the layer-four result, even though a recipient usually
/// no longer has planeswalker type by the time ability or base stats apply.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn loyalty_creature_applications<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> impl Iterator<Item = u64> {
    let object = world.object(id);
    let (_, changes) = if object.zone == Zone::Battlefield
        && world.counter_count(id, CounterKind::Loyalty) > 0
        && type_providers(world).is_some_and(|index| !index.loyalty.is_empty())
    {
        // Later global additions of land and artifact never change whether
        // a loyalty conversion was applicable at its layer-four timestamp.
        kind_timeline(
            world,
            id,
            original_kinds(world, id, object),
            TypeDetail::Creature,
        )
    } else {
        (0, Vec::new())
    };
    changes.into_iter().filter_map(|(time, change)| {
        matches!(change, CardTypeChange::LoyaltyPlaneswalkerCreature).then_some(time)
    })
}

/// Latest layer-four provider applying to other creatures. Its effect began
/// before layer six and still applies if the provider subsequently loses abilities.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn other_creatures_food_timestamp<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<u64> {
    type_providers(world)?.food_time(id)
}

/// Fast entry paths have no entrant-specific layer-four changes. The existing
/// creature-to-Food effects still apply when determining entry replacements.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn fast_entry_kinds<W: CharacteristicWorld + ?Sized>(
    world: &W,
    entrant: CardId,
    controller: Player,
    mut kinds: u16,
    starting_loyalty: u64,
    nontoken: bool,
    aura: bool,
) -> u16 {
    let Some(index) = type_providers(world) else {
        return kinds;
    };
    if kinds & 64 != 0 && starting_loyalty > 0 && !index.loyalty.is_empty() {
        kinds = 1;
    }
    let controlled = &index.controlled[controller.index()];
    if kinds & ENCHANTMENT_KIND != 0
        && kinds & CREATURE_KIND == 0
        && !aura
        && let Some(animation) = index.enchantment_animation(world, controller)
        && animation
            .types
            .iter()
            .take(2)
            .any(|&(_, source)| source.card != entrant)
    {
        kinds |= CREATURE_KIND;
    }
    if kinds & (1 | 16) == CREATURE_KIND && index.food_time(entrant).is_some() {
        kinds |= 16;
    }
    if nontoken && kinds & 1 != 0 && !controlled.creature_lands.is_empty() {
        kinds |= 2;
    }
    let artifact_since = if kinds & 16 != 0 {
        Some(0)
    } else if nonland_permanent(kinds) {
        controlled.nonland_artifacts.first().map(|row| row.0)
    } else {
        None
    };
    if let Some(since) = artifact_since {
        kinds |= 16;
        if nontoken
            && controlled
                .artifact_lands
                .last()
                .is_some_and(|row| row.0 >= since)
        {
            kinds |= 2;
        }
    }
    kinds
}

/// For each source, use its timestamp if the type is present then.
/// Otherwise wait for the first later change that adds it. Scan changes
/// and queries once in timestamp order, returning answers in source order.
/// All effects sharing a query's timestamp apply before testing the type.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn first_type_times(
    mut kinds: u16,
    changes: &[(u64, CardTypeChange)],
    mask: u16,
    times: impl Iterator<Item = u64>,
) -> (u16, Vec<Option<u64>>) {
    let mut queries: Vec<_> = times.enumerate().collect();
    linear::order(&mut queries, |&(_, time)| u128::from(time));
    let mut answers = legality_work::table(None, queries.len());
    let mut pending = queries.as_slice();
    type_reads(changes.len());
    for &(time, change) in legality_work::rows(changes) {
        let had_type = kinds & mask != 0;
        kinds = change.apply(kinds);
        if !had_type && kinds & mask == 0 {
            continue;
        }
        while let Some((&(index, since), rest)) = pending.split_first()
            && since < time
        {
            answers[index] = Some(if had_type { since } else { time });
            pending = rest;
        }
    }
    if kinds & mask != 0 {
        for &(index, since) in pending {
            answers[index] = Some(since);
        }
    }
    (kinds, answers)
}

/// Return the start of the uninterrupted interval containing this card type.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn kind_scope_timestamp(kinds: u16, changes: &[(u64, CardTypeChange)], mask: u16) -> Option<u64> {
    type_scope_timestamp(kinds, changes, |kinds| kinds & mask != 0)
}

fn type_scope_timestamp(
    mut kinds: u16,
    changes: &[(u64, CardTypeChange)],
    in_scope: impl Fn(u16) -> bool,
) -> Option<u64> {
    let mut latest = 0;
    for &(timestamp, change) in changes {
        let was_in_scope = in_scope(kinds);
        kinds = change.apply(kinds);
        if !was_in_scope && in_scope(kinds) {
            latest = timestamp;
        }
    }
    in_scope(kinds).then_some(latest)
}

/// A creature-only subtype grant depends on an effect which first animates its
/// recipient. Its type addition follows that effect even with an older source.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn creature_addition_timestamp<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<u64> {
    let object = world.object(id);
    let (result, changes) = kind_timeline(
        world,
        id,
        original_kinds(world, id, object),
        TypeDetail::Creature,
    );
    kind_scope_timestamp(result, &changes, 1).filter(|&timestamp| timestamp != 0)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub(super) fn name<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> &'static str {
    let base = || rooms::battlefield_name(world, id).unwrap_or_else(|| world.copiable_name(id));
    match world.object(id).zone {
        Zone::Stack => world.game().effective_spell_card(id).name(),
        Zone::Battlefield => battlefield_name_change(world, id).unwrap_or_else(base),
        _ => base(),
    }
}

/// The names a battlefield object actually has, using separate halves for Rooms.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn battlefield_names<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> [&'static str; 2] {
    battlefield_names_with_room_doors(world, id, || {
        rooms::doors(world, id).or_rollback("battlefield Room")
    })
}

/// Supply a query-local Room lookup when examining names across the battlefield.
pub(super) fn battlefield_names_with_room_doors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    room_doors: impl FnOnce() -> rooms::RoomDoors,
) -> [&'static str; 2] {
    let Some(room) = rooms::named_halves(world, id) else {
        return [name(world, id), ""];
    };
    if let Some(name) = battlefield_name_change(world, id)
        .or_else(|| world.recipe(id).overrides.and_then(|value| value.name))
    {
        return [name, ""];
    }
    let doors = room_doors();
    RoomDoor::ALL.map(|door| {
        if doors.is_open(door) {
            room.halves[door.index()].name()
        } else {
            ""
        }
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn battlefield_name_change<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<&'static str> {
    if world.roles().is_none_or(|r| {
        r.characteristic_sources.is_empty()
            && !animations(world, id).any(|row| row.name.is_some() || row.equipment_name.is_some())
    }) {
        return None;
    }
    aura_effects(world, id)
        .into_iter()
        .filter_map(|(t, s)| s.name.map(|name| (t, name)))
        .chain(animations(world, id).filter_map(|row| {
            row.name
                .or(row.equipment_name)
                .map(|name| (row.timestamp, name))
        }))
        .max_by_key(|e| e.0)
        .map(|(_, name)| name)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub(super) fn colors<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> u8 {
    let object = world.object(id);
    if object.zone == Zone::Stack {
        return stack_colors(world, id, world.game().effective_spell_card(id));
    }
    colors_with_base(world, id, || {
        rooms::battlefield_colors(world, id).unwrap_or_else(|| world.recipe(id).copiable_colors())
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn stack_colors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    face: Card,
) -> u8 {
    ability_evaluation::animation_rows(world, world.reference(id))
        .fold(face.colors(), |colors, row| {
            row.colors.unwrap_or(colors) | row.additional_colors
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn colors_with_base<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    base: impl FnOnce() -> u8,
) -> u8 {
    if world.object(id).zone != Zone::Battlefield
        || world.roles().is_none_or(|r| {
            r.characteristic_sources.is_empty()
                && !animations(world, id)
                    .any(|row| row.colors.is_some() || row.additional_colors != 0)
        })
    {
        return base();
    }
    // Layer five reads the Aura's words, independently of changes on its host.
    let attachments = map_aura_effects(world, id, |spec, words| {
        let mask = spec
            .colors
            .iter()
            .fold(0u8, |bits, c| bits | (1 << c.index()));
        (spec.form, words.colors(mask))
    });
    let setter = attachments
        .iter()
        .copied()
        .filter_map(|(timestamp, (form, colors))| {
            if matches!(
                form,
                PermanentForm::AddCreature
                    | PermanentForm::AddCreatureIfVehicle
                    | PermanentForm::Enchantment
                    | PermanentForm::CreatureWithoutPlaneswalker
                    | PermanentForm::AddCreatureSubtypes
                    | PermanentForm::AddCreatureSubtypesAndColors
            ) || (matches!(
                form,
                PermanentForm::Preserve
                    | PermanentForm::AddCardTypes(_)
                    | PermanentForm::TreasureArtifact
            ) && colors == 0)
            {
                return None;
            }
            Some((timestamp, colors))
        })
        .chain(chosen_aura_colors(world, id))
        .chain(
            type_providers(world)
                .and_then(|index| index.nonland_color_time(world, id))
                .map(|time| (time, 31)),
        )
        .chain(
            animations(world, id)
                .filter_map(|row| row.colors.map(|colors| (row.timestamp, colors))),
        )
        .max_by_key(|row| row.0);
    let colors = setter.map_or_else(base, |(_, colors)| colors);
    attachments
        .into_iter()
        .filter_map(|(timestamp, (form, colors))| {
            matches!(form, PermanentForm::AddCreatureSubtypesAndColors)
                .then_some((timestamp, colors))
        })
        .chain(animations(world, id).map(|row| (row.timestamp, row.additional_colors)))
        .filter(|&(timestamp, additions)| {
            additions != 0 && setter.is_none_or(|(time, _)| timestamp > time)
        })
        .fold(colors, |colors, (_, additions)| colors | additions)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub(super) fn base_changes<W: CharacteristicWorld + ?Sized>(
    world: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
) -> Vec<(u64, (i128, i128))> {
    if world
        .roles()
        .is_none_or(|r| r.characteristic_sources.is_empty())
        && world.roles().is_none_or(|r| r.animations.is_empty())
    {
        return Vec::new();
    }
    changed_base(world, id)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn changed_base<W: CharacteristicWorld + ?Sized>(
    world: &characteristic_query::CharacteristicQuery<'_, W>,
    id: CardId,
) -> Vec<(u64, (i128, i128))> {
    // Earlier characteristic layers cannot depend on the ability evaluator.
    // Layer 7b can use its exact group result, including effects that began in
    // an earlier layer and remain applicable under CR 613.6.
    let mut changes = attached_effects(
        world,
        id,
        |source, index, group| world.continuous_group_available(source, index, group),
        |fragment, _| match fragment {
            StaticAbilityFragment::AttachedCharacteristics(spec) => spec.base,
            StaticAbilityFragment::AttachedCreatureBase(power, toughness)
                if world.kinds(id) & 1 != 0 =>
            {
                Some((*power, *toughness))
            }
            _ => None,
        },
    );
    changes.extend(animations(world, id).filter_map(|row| {
        if row
            .base_except_subtype
            .is_some_and(|subtype| world.subtypes(id).has(world.definition(id), subtype))
        {
            return None;
        }
        let base = if row.mana_value_base {
            let value = i128::from(world.mana_value(id));
            Some((value, value))
        } else {
            row.base
        }?;
        Some((row.timestamp, base))
    }));
    if let Some(timestamp) = loyalty_creature_applications(world, id).last() {
        let loyalty = i128::from(world.counter_count(id, CounterKind::Loyalty));
        changes.push((timestamp, (loyalty, loyalty)));
    }
    if let Some(time) = type_providers(world).and_then(|index| {
        index
            .enchantment_animation(world, world.object(id).controller)?
            .base_time(world.reference(id))
    }) && world.kinds(id) & ENCHANTMENT_KIND != 0
        && !is_layer_four_aura(world, id)
    {
        let value = i128::from(world.mana_value(id));
        changes.push((time, (value, value)));
    }
    changes
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum SubtypeChange {
    Named(&'static [&'static str], bool),
    Add(&'static [&'static str]),
    RemoveCreatureTypes,
    FilterByEffectiveCardTypes,
    Chosen(crate::cards::CreatureType),
    Granted(crate::cards::CreatureType, Option<&'static str>),
    All,
    LandOnly,
    BasicLand(crate::cards::BasicLandType),
    AddBasicLand(crate::cards::BasicLandType),
    FoodOnly,
    AuraOnly,
    FoodArtifact,
    AddFood,
    TreasureOnly,
    EquipmentOnly,
    RemoveEquipment,
}
fn attached_subtype_change(spec: &AttachedCharacteristics) -> Option<SubtypeChange> {
    let change = match spec.form {
        PermanentForm::Creature => SubtypeChange::Named(spec.creature_types, true),
        PermanentForm::Land => SubtypeChange::LandOnly,
        PermanentForm::FoodArtifact => SubtypeChange::FoodArtifact,
        PermanentForm::TreasureArtifact => SubtypeChange::TreasureOnly,
        PermanentForm::Preserve | PermanentForm::PreserveWithColors => {
            SubtypeChange::Named(spec.creature_types, false)
        }
        PermanentForm::AddCreature
        | PermanentForm::AddCardTypes(_)
        | PermanentForm::AddCreatureSubtypes
        | PermanentForm::AddCreatureSubtypesAndColors => SubtypeChange::Add(spec.creature_types),
        PermanentForm::CreatureWithoutPlaneswalker | PermanentForm::Enchantment => {
            SubtypeChange::FilterByEffectiveCardTypes
        }
        PermanentForm::AddCreatureIfVehicle => return None,
    };
    Some(change)
}

fn animation_subtype_change(row: &AnimationView) -> Option<SubtypeChange> {
    let change = if row.reconfigured {
        SubtypeChange::RemoveCreatureTypes
    } else if row.food_only {
        SubtypeChange::FoodOnly
    } else if row.equipment_name.is_some() {
        SubtypeChange::EquipmentOnly
    } else if row.artifact_noncreature || row.enchantment_noncreature {
        // Filter correlated subtypes after resolving the type changes.
        return None;
    } else if row.all_creature_types {
        SubtypeChange::All
    } else {
        let types = row.creature_types?;
        if row.additional_creature_types {
            SubtypeChange::Add(types)
        } else {
            SubtypeChange::Named(types, false)
        }
    };
    Some(change)
}

fn vehicle_since<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    kinds: u16,
    type_changes: &[(u64, CardTypeChange)],
    auras: &[(u64, &'static AttachedCharacteristics)],
    conditional_creature: Option<SourceCreatureChange>,
) -> Option<u64> {
    // The Creature addition cannot create a Vehicle subtype. Use only the
    // independent layer-four changes that can affect that artifact subtype.
    let vehicle_changes = auras
        .iter()
        .filter_map(|&(time, spec)| attached_subtype_change(spec).map(|change| (time, change)))
        .chain(conditional_creature.and_then(|row| Some((row.timestamp, row.subtypes?))))
        .chain(returned_auras::row(world, id).map(|row| (row.timestamp, SubtypeChange::AuraOnly)))
        .chain(source_type_forms(world, id).map(|(row, _, change)| (row.timestamp, change)))
        .chain(
            animations(world, id)
                .filter_map(|row| Some((row.timestamp, animation_subtype_change(row)?))),
        )
        .filter(|(_, change)| {
            matches!(
                change,
                SubtypeChange::Named(_, true)
                    | SubtypeChange::AuraOnly
                    | SubtypeChange::FoodOnly
                    | SubtypeChange::FoodArtifact
                    | SubtypeChange::TreasureOnly
                    | SubtypeChange::EquipmentOnly
                    | SubtypeChange::LandOnly
            )
        })
        .collect();
    let subtype_since = subtypes::vehicle_subtype_since(world.recipe(id), vehicle_changes)?;
    legality_work::charge(type_changes.len());
    type_reads(type_changes.len());
    let artifact_since = kind_scope_timestamp(kinds, type_changes, 16).or_else(|| {
        // Global Artifact additions may restore the card type without
        // replacing the existing artifact subtype.
        let nonland_artifact = type_scope_timestamp(kinds, type_changes, nonland_permanent)
            .and_then(|scope| {
                let recipient = world.object(id);
                if recipient.zone != Zone::Battlefield {
                    return None;
                }
                type_providers(world)?.controlled[recipient.controller.index()]
                    .nonland_artifacts
                    .first()
                    .map(|row| row.0.max(scope))
            });
        let food = kind_scope_timestamp(kinds, type_changes, 1)
            .zip(other_creatures_food_timestamp(world, id))
            .map(|(start, time)| time.max(start));
        nonland_artifact.into_iter().chain(food).min()
    })?;
    Some(artifact_since.max(subtype_since))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub(super) fn subtype_changes<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    all_types: bool,
) -> Vec<(u64, SubtypeChange)> {
    if world.roles().is_none_or(|r| {
        r.characteristic_sources.is_empty()
            && r.animations.is_empty()
            // An enchantment can gain the Aura subtype without changing card types.
            && r.returned_auras.is_none()
            && source_conditional_creature(world, id).is_none()
            && remove_creature_timestamp(world, id).is_none()
            && source_type_forms(world, id).next().is_none()
    }) {
        return Vec::new();
    }
    changed_subtypes(world, id, all_types)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn changed_subtypes<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    all_types: bool,
) -> Vec<(u64, SubtypeChange)> {
    // CR 205.3d, 613.7. A creature subtype must have a supporting
    // type at its timestamp and at the end of layer four. Resolve all
    // these predicates together, preserving stable order for equal times.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Condition {
        Always,
        CreatureOrKindred,
        Neither,
    }
    use Condition::*;
    let timeline = std::cell::LazyCell::new(|| {
        kind_timeline(
            world,
            id,
            original_kinds(world, id, world.object(id)),
            TypeDetail::kinds(all_types),
        )
    });
    let creature_since =
        std::cell::LazyCell::new(|| kind_scope_timestamp(timeline.0, &timeline.1, 1));
    let mut dependent_attachments = Vec::new();
    let mut changes: Vec<_> = aura_effects(world, id)
        .into_iter()
        .filter_map(|(time, s)| {
            let change = attached_subtype_change(s)?;
            match s.form {
                PermanentForm::AddCardTypes(_) => {
                    return Some((time, change, CreatureOrKindred));
                }
                PermanentForm::AddCreatureSubtypes
                | PermanentForm::AddCreatureSubtypesAndColors => {
                    // A live grant depends on the animation that creates its recipient.
                    let time = time.max(creature_since.unwrap_or(0));
                    dependent_attachments.push((time, change, CreatureOrKindred));
                    return None;
                }
                _ => {}
            }
            Some((time, change, Always))
        })
        .collect();
    if let Some(change) = source_conditional_creature(world, id)
        && let Some(subtypes) = change.subtypes
    {
        changes.push((
            change.timestamp,
            subtypes,
            if change.kinds != 0 {
                Always
            } else {
                CreatureOrKindred
            },
        ));
    }
    if let Some(timestamp) = remove_creature_timestamp(world, id) {
        changes.push((timestamp, SubtypeChange::RemoveCreatureTypes, Neither));
    }
    if let Some(row) = returned_auras::row(world, id) {
        changes.push((row.timestamp, SubtypeChange::AuraOnly, Always));
    }
    changes.extend(
        source_type_forms(world, id).map(|(row, _, change)| (row.timestamp, change, Always)),
    );
    changes.extend(
        animations(world, id)
            .filter(|row| row.loses_equipment)
            .map(|row| (row.timestamp, SubtypeChange::RemoveEquipment, Always)),
    );
    changes.extend(animations(world, id).filter_map(|row| {
        let change = animation_subtype_change(row)?;
        let condition = match change {
            SubtypeChange::RemoveCreatureTypes if row.reconfigured => Neither,
            SubtypeChange::FoodOnly | SubtypeChange::EquipmentOnly => Always,
            _ if row.preserve_card_types => CreatureOrKindred,
            _ => Always,
        };
        Some((row.timestamp, change, condition))
    }));
    // A dependent grant follows the subtype change on the enabling animation.
    changes.extend(dependent_attachments);
    if all_types
        && let Some(timestamp) = other_creatures_food_timestamp(world, id)
        && let Some(start) = *creature_since
    {
        changes.push((timestamp.max(start), SubtypeChange::AddFood, Always));
    }
    if changes.iter().all(|c| c.2 == Always) {
        return changes
            .into_iter()
            .map(|(time, change, _)| (time, change))
            .collect();
    }
    let mask = 1 | 128;
    let (final_kinds, applies) =
        first_type_times(timeline.0, &timeline.1, mask, changes.iter().map(|c| c.0));
    changes
        .into_iter()
        .zip(applies)
        .filter_map(|((time, change, condition), at)| {
            let eligible = final_kinds & mask != 0 && at == Some(time);
            match condition {
                Always => true,
                CreatureOrKindred => eligible,
                Neither => !eligible,
            }
            .then_some((time, change))
        })
        .collect()
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn add_characteristics(
        &mut self,
        item: &SpellView,
        subject: Subject,
        addition: CharacteristicAddition,
    ) {
        let recipients: Vec<_> = self
            .permanent_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        self.add_characteristics_to(&recipients, addition);
    }
    pub(super) fn add_characteristics_to(
        &mut self,
        recipients: &[ObjectRef],
        addition: CharacteristicAddition,
    ) {
        assert!(
            addition
                .creature_types
                .iter()
                .all(|name| crate::cards::is_creature_type(name))
        );
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let turn = self.state.turn;
        self.state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .animations
            .extend(
                recipients
                    .iter()
                    .copied()
                    .map(|object| characteristic_addition_view(object, timestamp, addition, turn)),
            );
    }
    pub(super) fn animate_source_if_noncreature(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        ability: u16,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
            || self.is_creature(source.id)
        {
            return;
        }
        self.animate_source(item, spec);
        let timestamp = self
            .state
            .roles
            .as_ref()
            .or_rollback("active roles")
            .animations
            .last()
            .or_rollback("animations")
            .timestamp;
        self.grant_source_permanent_trigger(item, ability, timestamp);
    }
    pub(super) fn animate_source_with_ability_if_noncreature(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        kind: SelfGrantedAbilityKind,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
            || self.is_creature(source.id)
        {
            return;
        }
        self.animate_source(item, spec);
        let timestamp = self
            .state
            .roles
            .as_ref()
            .or_rollback("active roles")
            .animations
            .last()
            .or_rollback("animations")
            .timestamp;
        self.grant_self_ability_at(item, kind, timestamp);
    }
    pub(super) fn animate_source(&mut self, item: &SpellView, spec: AnimationSpec) {
        self.change_subject_form(
            item,
            Subject::Source,
            AnimationTypeMode::AddCreature,
            spec,
            None,
        );
    }
    pub(super) fn become_legendary_equipment(
        &mut self,
        item: &SpellView,
        name: &'static str,
        equip: u16,
        power: i32,
        toughness: i32,
    ) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let roles = self.state.roles.as_mut().or_rollback("active roles");
        roles.animations.push(AnimationView {
            legendary: true,
            equipment_name: Some(name),
            ..artifact_noncreature_form(source, timestamp)
        });
        // At the shared timestamp the resolved removal precedes the acquired
        // abilities in layer six. Later grants can still apply to this object.
        roles
            .resolved_ability_modifications
            .push(ResolvedAbilityModificationView {
                recipient: source,
                source,
                keywords: Keywords::NONE,
                timestamp,
            });
        self.grant_recipient_ability(
            source,
            item.trigger_definition(),
            SelfGrantedAbilityKind::EquipAndBoost {
                equip,
                power,
                toughness,
            },
            timestamp,
            None,
        );
        if !self.state.attachment_sources.contains(&source.card) {
            self.state.attachment_sources.push(source.card);
        }
        self.refresh_copy_grant_availability();
    }
    pub(super) fn animate_source_form(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        colors: Option<u8>,
    ) -> Option<AnimationView> {
        self.change_object_form_colored(
            item.source?.object,
            spec,
            AnimationTypeMode::AddCreature,
            colors,
            AnimationLimit::AsSpecified,
        )
    }
    pub(super) fn become_named_legendary_creature(
        &mut self,
        item: &SpellView,
        name: &'static str,
        base: (i128, i128),
        ability: SelfGrantedAbilityKind,
    ) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        let spec = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some(base),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        if let Some(timestamp) = self.add_named_legendary_animation(
            source,
            name,
            spec,
            AnimationTypeMode::ReplaceWithCreature,
        ) {
            self.grant_recipient_ability(
                source,
                item.trigger_definition(),
                ability,
                timestamp,
                None,
            );
        }
    }

    pub(super) fn animate_targets_as_named_legendary(
        &mut self,
        item: &SpellView,
        name: &'static str,
        spec: AnimationSpec,
    ) {
        for target in &item.targets {
            if let Some(object) = target.object {
                self.add_named_legendary_animation(
                    object,
                    name,
                    spec,
                    AnimationTypeMode::AddCreature,
                );
            }
        }
    }

    fn add_named_legendary_animation(
        &mut self,
        object: ObjectRef,
        name: &'static str,
        spec: AnimationSpec,
        mode: AnimationTypeMode,
    ) -> Option<u64> {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return None;
        }
        let timestamp = self.next_role_timestamp();
        self.apply_resolved_animation(AnimationView {
            name: Some(name),
            legendary: true,
            ..animation_view(object, timestamp, spec, mode, None, self.state.turn)
        });
        Some(timestamp)
    }
    pub(super) fn add_artifact_to_targets(&mut self, item: &SpellView) {
        let spec = AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        };
        self.change_targets_form(item, spec, AnimationTypeMode::PreserveCardTypes);
    }
    pub(super) fn animate_search_result_with_counters(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        colors: u8,
        counter: CounterKind,
        amount: AmountValue,
    ) {
        let Some(object) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.search_result.as_ref()?.entered)
        else {
            return;
        };
        if self
            .change_object_form_colored(
                object,
                spec,
                AnimationTypeMode::AddCreature,
                Some(colors),
                AnimationLimit::AsSpecified,
            )
            .is_some()
        {
            let amount = u64::try_from(self.item_amount(amount, item))
                .capacity("search result counters exhausted");
            self.effect_counter(
                object.card,
                counter,
                amount,
                replacements::ResumeMode::Program,
            );
        }
    }

    pub(super) fn change_subject_form(
        &mut self,
        item: &SpellView,
        subject: Subject,
        mode: AnimationTypeMode,
        spec: AnimationSpec,
        colors: Option<u8>,
    ) {
        if subject == Subject::Targets {
            self.change_targets_form_with_limit(
                item,
                spec,
                mode,
                colors,
                AnimationLimit::AsSpecified,
            );
        } else if let Some(id) = self.single_permanent_subject(item, subject) {
            self.change_object_form_colored(
                self.object_ref(id),
                spec,
                mode,
                colors,
                AnimationLimit::AsSpecified,
            );
        }
    }
    pub(super) fn change_targets_form(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        type_mode: AnimationTypeMode,
    ) {
        self.change_targets_form_with_limit(
            item,
            spec,
            type_mode,
            None,
            AnimationLimit::AsSpecified,
        );
    }
    pub(super) fn replace_targets_without_abilities(
        &mut self,
        item: &SpellView,
        color: crate::cards::ChoiceColor,
        creature_types: &'static [&'static str],
        base: (i128, i128),
    ) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        let spec = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(creature_types),
            base: Some(base),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(recipient) = target.object
                && let Some(row) = self.change_object_form_colored(
                    recipient,
                    spec,
                    AnimationTypeMode::ReplaceWithCreature,
                    Some(1 << color.index()),
                    AnimationLimit::AsSpecified,
                )
            {
                // A later ability grant survives. The source can leave with
                // no effect on the recipient's new form or ability loss.
                self.state
                    .roles
                    .as_mut()
                    .or_rollback("active roles")
                    .resolved_ability_modifications
                    .push(ResolvedAbilityModificationView {
                        recipient,
                        source,
                        keywords: Keywords::NONE,
                        timestamp: row.timestamp,
                    });
            }
        }
        self.refresh_copy_grant_availability();
    }
    pub(super) fn animate_targets_with_ability(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        kind: SelfGrantedAbilityKind,
    ) {
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(object) = target.object
                && let Some(row) = self.change_object_form_colored(
                    object,
                    spec,
                    AnimationTypeMode::AddCreature,
                    None,
                    AnimationLimit::AsSpecified,
                )
            {
                self.grant_recipient_ability(
                    object,
                    item.trigger_definition(),
                    kind,
                    row.timestamp,
                    row.expires_turn,
                );
            }
        }
    }
    pub(super) fn animate_targets_with_mana_value_base(
        &mut self,
        item: &SpellView,
        until_next_turn: bool,
    ) {
        let spec = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        let limit = if until_next_turn {
            AnimationLimit::NextTurn(item.controller)
        } else {
            AnimationLimit::AsSpecified
        };
        self.change_targets_form_with_limit(
            item,
            spec,
            AnimationTypeMode::AddCreatureWithManaValueBase,
            None,
            limit,
        );
    }

    pub(super) fn animate_targets_until_next_turn(
        &mut self,
        item: &SpellView,
        creature_types: AnimationCreatureTypes,
        base: (i128, i128),
        keywords: Keywords,
    ) {
        let spec = AnimationSpec {
            artifact: false,
            creature_types,
            base: Some(base),
            keywords,
            duration: AnimationDuration::Permanent,
        };
        self.change_targets_form_with_limit(
            item,
            spec,
            AnimationTypeMode::AddCreature,
            None,
            AnimationLimit::NextTurn(item.controller),
        );
    }
    pub(super) fn animate_object_until_next_turn(
        &mut self,
        object: ObjectRef,
        spec: AnimationSpec,
        player: Player,
    ) {
        self.change_object_form_colored(
            object,
            spec,
            AnimationTypeMode::AddCreature,
            None,
            AnimationLimit::NextTurn(player),
        );
    }
    fn change_targets_form_with_limit(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        type_mode: AnimationTypeMode,
        colors: Option<u8>,
        limit: AnimationLimit,
    ) {
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(object) = target.object
            {
                self.change_object_form_colored(object, spec, type_mode, colors, limit);
            }
        }
    }
    pub(super) fn grant_legendary_creature_types(
        &mut self,
        item: &SpellView,
        subject: Subject,
        types: &'static [&'static str],
    ) {
        assert!(types.iter().all(|t| crate::cards::is_creature_type(t)));
        let spec = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Additional(types),
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        for id in self.permanent_subjects(item, subject) {
            self.change_object_form(self.object_ref(id), spec, AnimationTypeMode::AddLegendary);
        }
    }

    pub(super) fn grant_all_creature_types(&mut self, item: &SpellView, subject: Subject) {
        let spec = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::All,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        let recipients = self.permanent_subjects(item, subject);
        for id in recipients {
            if self.on_battlefield(id) && self.is_creature(id) {
                self.change_object_form(
                    self.object_ref(id),
                    spec,
                    AnimationTypeMode::PreserveCardTypes,
                );
            }
        }
    }
    pub(super) fn animate_targets_while_source_tapped(
        &mut self,
        item: &SpellView,
        spec: AnimationSpec,
        colors: Option<u8>,
    ) {
        if item
            .source_quantity_lki
            .as_ref()
            .is_some_and(|facts| facts.source_tap_duration_ended == Some(true))
        {
            return;
        }
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if !self.on_battlefield(source.card)
            || self.object_ref(source.card) != source
            || !self.state.objects[source.card as usize].tapped
        {
            return;
        }
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(object) = target.object
            {
                self.change_object_form_colored(
                    object,
                    spec,
                    AnimationTypeMode::AddCreature,
                    colors,
                    AnimationLimit::WhileSourceTapped(source),
                );
            }
        }
    }
    pub(super) fn animate_targets_while_source_remains(
        &mut self,
        item: &SpellView,
        artifact: bool,
        base: (i128, i128),
    ) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return;
        }
        let spec = AnimationSpec {
            artifact,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some(base),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        };
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(object) = target.object
            {
                let _ = self.change_object_form_colored(
                    object,
                    spec,
                    AnimationTypeMode::AddCreature,
                    None,
                    AnimationLimit::WhileSourceOnBattlefield(source),
                );
            }
        }
    }
    pub(super) fn animate_noncreature_targets(&mut self, item: &SpellView, spec: AnimationSpec) {
        for target in &item.targets {
            if self.same_target_object(*target)
                && let Some(object) = target.object
                && !self.is_creature(object.card)
            {
                self.change_object_form(object, spec, AnimationTypeMode::AddCreature);
            }
        }
    }
    pub(super) fn replace_controlled_permanent_forms(
        &mut self,
        controller: Player,
        kinds: u16,
        color: crate::cards::ChoiceColor,
        spec: AnimationSpec,
    ) {
        let query = self.characteristic_query();
        let recipients = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == controller
                    && query.kinds(id) & kinds != 0)
                    .then(|| self.object_ref(id))
            })
            .collect::<Vec<_>>();
        if recipients.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let turn = self.state.turn;
        let colors = Some(1 << color.index());
        let count = recipients.len();
        self.state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .animations
            .extend(recipients.into_iter().map(|object| {
                animation_view(
                    object,
                    timestamp,
                    spec,
                    AnimationTypeMode::ReplaceWithCreature,
                    colors,
                    turn,
                )
            }));
        self.filter_animation_grants(count, spec.keywords);
    }

    pub(super) fn change_player_creature_form(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        spec: AnimationSpec,
        colors: Option<u8>,
        remove: bool,
    ) {
        let Some(source) = item.source else { return };
        // Freeze a single cohort before removing any ability that might animate a recipient.
        let recipients: Vec<_> = self
            .player_creature_recipients(players, item)
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect();
        if remove {
            self.remove_abilities_exact(&recipients, source.object, item.controller, spec.duration);
        }
        for recipient in recipients {
            self.change_object_form_colored(
                recipient,
                spec,
                AnimationTypeMode::PreserveCardTypes,
                colors,
                AnimationLimit::AsSpecified,
            );
        }
    }

    pub(super) fn change_object_form(
        &mut self,
        object: ObjectRef,
        spec: AnimationSpec,
        type_mode: AnimationTypeMode,
    ) {
        let _ = self.change_object_form_colored(
            object,
            spec,
            type_mode,
            None,
            AnimationLimit::AsSpecified,
        );
    }
    fn change_object_form_colored(
        &mut self,
        object: ObjectRef,
        spec: AnimationSpec,
        type_mode: AnimationTypeMode,
        colors: Option<u8>,
        limit: AnimationLimit,
    ) -> Option<AnimationView> {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return None;
        }
        let timestamp = self.next_role_timestamp();
        let mut row = animation_view(object, timestamp, spec, type_mode, colors, self.state.turn);
        match limit {
            AnimationLimit::AsSpecified => {}
            AnimationLimit::NextTurn(player) => row.expires_at_next_turn_of = Some(player),
            AnimationLimit::WhileSourceTapped(source) => row.while_source_tapped = Some(source),
            AnimationLimit::WhileSourceOnBattlefield(source) => {
                row.while_source_on_battlefield = Some(source)
            }
        }
        Some(self.apply_resolved_animation(row))
    }

    pub(super) fn apply_resolved_animation(&mut self, row: AnimationView) -> AnimationView {
        self.state
            .roles
            .get_or_insert_default()
            .animations
            .push(row);
        self.filter_animation_grants(1, row.keywords);
        *self
            .state
            .roles
            .as_ref()
            .or_rollback("animation roles")
            .animations
            .last()
            .or_rollback("new animation")
    }

    fn filter_animation_grants(&mut self, count: usize, keywords: Keywords) {
        if keywords == Keywords::NONE {
            return;
        }
        // A former land may now be a creature. Read the type change first,
        // then freeze the allowed parts of this resolution's keyword grants.
        let prohibitions = ability_evaluation::KeywordProhibitions::for_grant(self, keywords);
        let rows = &mut self
            .state
            .roles
            .as_mut()
            .or_rollback("animation roles")
            .animations;
        for i in rows.len() - count..rows.len() {
            let row = rows.get_mut(i).or_rollback("new animation");
            row.keywords = prohibitions.allowed(row.object.card, row.keywords);
        }
    }

    pub(super) fn choose_source_color_and_hexproof(&mut self, color: crate::cards::ChoiceColor) {
        let Some(source) = self.state.resolving.as_ref().and_then(|r| r.item.source) else {
            return;
        };
        let _ = self.change_object_form_colored(
            source.object,
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::hexproof_from_color(color),
                duration: AnimationDuration::EndOfTurn,
            },
            AnimationTypeMode::PreserveCardTypes,
            Some(1 << color.index()),
            AnimationLimit::AsSpecified,
        );
    }
    pub(super) fn forget_animations(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            if let Some(rows) = &mut state.returned_auras {
                rows.retain(|row| row.object != object);
                if rows.is_empty() {
                    state.returned_auras = None;
                }
            }
            state.animations.retain(|row| {
                row.object != object
                    && row.while_source_tapped != Some(object)
                    && row.while_source_on_battlefield != Some(object)
            });
        }
    }
    pub(super) fn end_phased_source_animations(&mut self, phased: &[ObjectRef]) {
        self.end_waiting_tap_durations(phased);
        if let Some(state) = &mut self.state.roles {
            state.animations.retain(|row| {
                row.while_source_on_battlefield
                    .is_none_or(|source| !phased.contains(&source))
                    && row
                        .while_source_tapped
                        .is_none_or(|source| !phased.contains(&source))
            });
        }
    }
    pub(super) fn expire_animations(&mut self) -> bool {
        let Some(state) = &mut self.state.roles else {
            return false;
        };
        let before = state.animations.len();
        state.animations.retain(|r| r.expires_turn.is_none());
        state.animations.len() != before
    }
    pub(super) fn expire_next_turn_animations(&mut self, player: Player) {
        if let Some(state) = &mut self.state.roles {
            state
                .animations
                .retain(|row| row.expires_at_next_turn_of != Some(player));
        }
    }
}

pub(super) fn characteristic_addition_view(
    object: ObjectRef,
    timestamp: u64,
    addition: CharacteristicAddition,
    turn: u32,
) -> AnimationView {
    let spec = AnimationSpec {
        artifact: false,
        creature_types: if addition.creature_types.is_empty() {
            AnimationCreatureTypes::Unchanged
        } else {
            AnimationCreatureTypes::Additional(addition.creature_types)
        },
        base: None,
        keywords: Keywords::NONE,
        duration: addition.duration,
    };
    AnimationView {
        additional_card_types: addition.card_types,
        additional_colors: addition.colors & 31,
        ..animation_view(
            object,
            timestamp,
            spec,
            AnimationTypeMode::PreserveCardTypes,
            None,
            turn,
        )
    }
}

/// Build the same form in committed and projected characteristic worlds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn animation_view(
    object: ObjectRef,
    timestamp: u64,
    spec: AnimationSpec,
    type_mode: AnimationTypeMode,
    colors: Option<u8>,
    turn: u32,
) -> AnimationView {
    AnimationView {
        object,
        timestamp,
        artifact: spec.artifact,
        land: matches!(type_mode, AnimationTypeMode::AddCreatureAndLand),
        preserve_card_types: matches!(
            type_mode,
            AnimationTypeMode::PreserveCardTypes | AnimationTypeMode::AddLegendary
        ),
        creature_only: matches!(type_mode, AnimationTypeMode::ReplaceWithCreature),
        loses_equipment: matches!(type_mode, AnimationTypeMode::AddCreatureWithoutEquipment),
        legendary: matches!(type_mode, AnimationTypeMode::AddLegendary),
        food_only: false,
        artifact_noncreature: false,
        equipment_name: None,
        reconfigured: false,
        name: None,
        enchantment_noncreature: false,
        additional_card_types: 0,
        colors,
        additional_colors: 0,
        creature_types: match spec.creature_types {
            AnimationCreatureTypes::Named(t) | AnimationCreatureTypes::Additional(t) => Some(t),
            _ => None,
        },
        all_creature_types: matches!(spec.creature_types, AnimationCreatureTypes::All),
        additional_creature_types: matches!(
            spec.creature_types,
            AnimationCreatureTypes::Additional(_)
        ),
        base: spec.base,
        mana_value_base: matches!(type_mode, AnimationTypeMode::AddCreatureWithManaValueBase),
        base_except_subtype: if let AnimationTypeMode::AddCreatureWithBaseExceptSubtype(subtype) =
            type_mode
        {
            Some(subtype)
        } else {
            None
        },
        keywords: spec.keywords,
        expires_turn: match spec.duration {
            AnimationDuration::EndOfTurn => Some(turn),
            AnimationDuration::Permanent => None,
        },
        expires_at_next_turn_of: None,
        while_source_tapped: None,
        while_source_on_battlefield: None,
    }
}

/// Same immutable form record for actual and speculative entry worlds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn food_form(object: ObjectRef, timestamp: u64) -> AnimationView {
    AnimationView {
        object,
        timestamp,
        artifact: true,
        land: false,
        preserve_card_types: false,
        creature_only: false,
        legendary: false,
        food_only: true,
        loses_equipment: false,
        artifact_noncreature: false,
        equipment_name: None,
        reconfigured: false,
        name: None,
        enchantment_noncreature: false,
        additional_card_types: 0,
        colors: None,
        additional_colors: 0,
        creature_types: None,
        all_creature_types: false,
        additional_creature_types: false,
        base: None,
        mana_value_base: false,
        base_except_subtype: None,
        keywords: Keywords::NONE,
        expires_turn: None,
        expires_at_next_turn_of: None,
        while_source_tapped: None,
        while_source_on_battlefield: None,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn apply_food_return(&mut self, recipient: ObjectRef, definition: Card) {
        let timestamp = self.next_role_timestamp();
        self.state
            .roles
            .get_or_insert_default()
            .animations
            .push(food_form(recipient, timestamp));
        self.grant_recipient_ability(
            recipient,
            definition,
            SelfGrantedAbilityKind::Activated { ability: 0 },
            timestamp,
            None,
        );
    }
    pub(super) fn return_opponents_battlefield_graveyard_as_food(&mut self, item: &SpellView) {
        let moves = self
            .state
            .battlefield_graveyard_entries
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter_map(|&r| {
                let o = self.object_view(r.card);
                if o.reference != r
                    || o.zone != Zone::Graveyard
                    || o.owner == item.controller
                    || o.is_token()
                    || o.kinds & 1 == 0
                {
                    return None;
                }
                let mut movement = self.entry_move(r.card, Zone::Battlefield, false);
                movement.controller = item.controller;
                movement.food_return = Some(item.trigger_definition());
                Some(movement)
            })
            .collect();
        self.stage_entries(moves, None);
    }
}

/// CR702.151b. This effect is created by the attachment event and survives
/// later ability removal. The timestamp orders it with ordinary animations.
pub(super) fn reconfigure_form(object: ObjectRef, timestamp: u64) -> AnimationView {
    AnimationView {
        reconfigured: true,
        ..animation_view(
            object,
            timestamp,
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            AnimationTypeMode::PreserveCardTypes,
            None,
            0,
        )
    }
}

/// CR611.2e form, shared by actual entry and speculative funding.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn artifact_noncreature_form(object: ObjectRef, timestamp: u64) -> AnimationView {
    AnimationView {
        food_only: false,
        artifact_noncreature: true,
        enchantment_noncreature: false,
        preserve_card_types: false,
        ..food_form(object, timestamp)
    }
}

/// A returned noncreature artifact enters as a flying Robot.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn flying_robot_form(object: ObjectRef, timestamp: u64) -> AnimationView {
    AnimationView {
        food_only: false,
        artifact: true,
        artifact_noncreature: false,
        preserve_card_types: false,
        creature_types: Some(&["Robot"]),
        base: Some((3, 3)),
        keywords: Keywords::FLYING,
        ..food_form(object, timestamp)
    }
}

/// Source-independent CR611.2e enchantment-only form.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn enchantment_noncreature_form(object: ObjectRef, timestamp: u64) -> AnimationView {
    AnimationView {
        food_only: false,
        artifact_noncreature: false,
        enchantment_noncreature: true,
        preserve_card_types: false,
        ..food_form(object, timestamp)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AnimationView {
    pub(super) fn color(
        object: ObjectRef,
        timestamp: u64,
        colors: u8,
        expires_turn: Option<u32>,
    ) -> Self {
        Self {
            object,
            timestamp,
            artifact: false,
            land: false,
            preserve_card_types: true,
            creature_only: false,
            legendary: false,
            food_only: false,
            artifact_noncreature: false,
            equipment_name: None,
            reconfigured: false,
            name: None,
            enchantment_noncreature: false,
            additional_card_types: 0,
            colors: Some(colors & 31),
            loses_equipment: false,
            additional_colors: 0,
            creature_types: None,
            all_creature_types: false,
            additional_creature_types: false,
            base: None,
            mana_value_base: false,
            base_except_subtype: None,
            keywords: Keywords::NONE,
            expires_turn,
            expires_at_next_turn_of: None,
            while_source_tapped: None,
            while_source_on_battlefield: None,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn set_color_effects(
        &mut self,
        subjects: &[CardId],
        colors: u8,
        duration: AnimationDuration,
    ) {
        for &id in subjects {
            if !matches!(
                self.state.objects[id as usize].zone,
                Zone::Battlefield | Zone::Stack
            ) {
                continue;
            }
            let reference = self.object_ref(id);
            let timestamp = self.next_role_timestamp();
            let expires = (duration == AnimationDuration::EndOfTurn).then_some(self.state.turn);
            self.state
                .roles
                .get_or_insert_default()
                .animations
                .push(AnimationView::color(reference, timestamp, colors, expires));
        }
    }
    pub(super) fn apply_mana_color_change(
        &mut self,
        recipe: ManaProduction,
        source: ObjectRef,
        production: Mana,
    ) {
        if matches!(recipe.base(), ManaProduction::AnyColorChangingSource(_))
            && self.object_ref(source.card) == source
            && self.on_battlefield(source.card)
        {
            let colors = production
                .iter()
                .enumerate()
                .take(5)
                .fold(0, |mask, (i, n)| mask | if *n > 0 { 1 << i } else { 0 });
            if colors != 0 {
                self.record_cast_mana_recolor(colors);
                self.set_color_effects(&[source.card], colors, AnimationDuration::EndOfTurn);
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn chosen_aura_colors<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> Vec<(u64, u8)> {
    if world.object(id).zone != Zone::Battlefield {
        return Vec::new();
    }
    ability_evaluation::characteristic_attachments(world, world.reference(id))
        .filter_map(|reference| {
            let provider = world.object(reference.card);
            if !provider
                .card
                .static_fragments()
                .any(|f| matches!(f, StaticAbilityFragment::AttachedChosenColor))
            {
                return None;
            }
            let EntryChoiceValue::Color(color) = world.entry_value(reference)? else {
                return None;
            };
            let timestamp = ability_evaluation::provider_time(world, reference)?;
            Some((timestamp, 1 << color.index()))
        })
        .collect()
}
