//! Resolve ability availability against one borrowed board, cast or payment world.
//! Static candidates stay registered while blank, so leaving the removal source
//! restores them without a zone change or mutable derived cache.
use super::ability_order::{
    GrantCondition, GrantedAbilityKey, GrantedAbilityKind, GrantedManaAbility, KeywordCohort,
    LayerSixAction, LayerSixEffect, LayerSixGrant, LayerSixObject, LayerSixResult, ManaGrantOrigin,
    SharedAbilityRecipients, apply_layer_six,
};
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{
    AbilityLayer, CastFilter, CountFilter, LiveStatRecipients, StaticAbilityFragment,
};

// Share a layer result only for the duration of the immutable borrow
// that produced it. The board, a proposed cast and a funding projection
// can all be live at once. Each projection gets its own scope.
// Addresses are compared only, never dereferenced or persisted.
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LayerOwner {
    Board(*const Game),
    Funding(*const ()),
    Cast {
        game: *const Game,
        source: ObjectRef,
        controller: Player,
        definition: Card,
    },
}

struct ControlledSubtypes {
    actor: Player,
    types: &'static [&'static str],
    words: TextChanges,
    found: bool,
}

struct FilteredCount {
    filter: CountFilter,
    controller: Player,
    name: Option<&'static str>,
    value: usize,
}

struct MoxColorFacts {
    tap_animated_sources: linear::IdSet,
    colors: [Option<u8>; 2],
}

type ExactRecipientRows = Rc<linear::IdMap<Vec<usize>>>;

struct StackSpellLookups {
    slots: linear::IdIndex,
    exile_on_exit: linear::IdSet,
}

struct Layers {
    owner: LayerOwner,
    needed: Option<bool>,
    removal: Option<bool>,
    face_up_removals: Option<Rc<FaceUpRemovals>>,
    opponent_face_up_prohibited: Option<bool>,
    priority_sources: Option<Rc<funding::PrioritySources>>,
    ordinary: Option<Rc<AbilityEvaluation>>,
    inherited: Option<Rc<AbilityEvaluation>>,
    controlled_subtypes: Vec<ControlledSubtypes>,
    cross_zone_creature_subtypes: [Option<(bool, subtypes::CreatureTypeSet)>; 2],
    owned_vampire_madness: [Option<bool>; 2],
    cycling_cards_in_graveyard: [Option<usize>; 2],
    graveyard_card_types: Option<stat_values::GraveyardCardTypes>,
    graveyard_card_colors: Option<[u8; 2]>,
    colorless_creatures: Option<[usize; 2]>,
    named_land_effects: Option<Rc<subtypes::NamedLandEffects>>,
    activation_locks: Option<Rc<entry_choices::ActivationLocks>>,
    attachment_costs: Option<Rc<combat_restrictions::AttachmentCosts>>,
    convoke_grants: Option<convoke::GrantIndex>,
    filtered_counts: Vec<FilteredCount>,
    devotion: Vec<(Player, u8, u64)>,
    noncreature_artifact_mana_values: Option<[i128; 2]>,
    hand_card_counts: Option<[usize; 2]>,
    hand_kinds: Option<[u16; 2]>,
    land_play_available: [Option<bool>; 2],
    controlled_creature_powers: [Option<Rc<ControlledCreaturePowers>>; 2],
    zero_cycling_mana: [Option<bool>; 2],
    controlled_land_mana_types: [Option<[u8; 3]>; 2],
    noncreature_cast_limits: [Option<cast_permissions::NoncreatureCastLimit>; 2],
    static_cast_restrictions: [Option<cast_permissions::StaticCastRestrictions>; 2],
    static_cast_timing_filters: [Option<Rc<Vec<CastFilter>>>; 2],
    spell_taxes: Option<Rc<spell_costs::StaticSpellTaxes>>,
    source_cast_name_bans: [Option<Rc<cast_permissions::SourceCastNameBans>>; 2],
    legendary_cast_enablers: [Option<bool>; 2],
    controlled_planeswalker_loyalty_twice: [Option<bool>; 2],
    planeswalker_loyalty_blocked: Option<bool>,
    enchanted_activation_prohibitions: Option<u8>,
    graveyard_activations_blocked: Option<bool>,
    legendary_grants: Option<linear::IdSet>,
    mox_color_facts: Option<MoxColorFacts>,
    return_linked_exile_counts: Option<linear::IdMap<u64>>,
    linked_exile_mana_values: Option<Box<LinkedManaValues>>,
    attackers: Option<Vec<usize>>,
    blockers: Option<Vec<usize>>,
    block_pairs: Option<linear::IdSet>,
    blockers_by_attacker: Option<Rc<linear::IdMap<Vec<ObjectRef>>>>,
    entries: Option<Vec<usize>>,
    turn_entries: Option<linear::IdIndex>,
    recipes: Option<Vec<usize>>,
    named_counters: Option<Vec<usize>>,
    attachments: Option<Rc<linear::IdMap<Vec<CardId>>>>,
    recipient_grants: Option<Rc<RecipientGrants>>,
    animations_by_recipient: Option<ExactRecipientRows>,
    characteristic_attachments: Option<ExactRecipientRows>,
    source_linked_characteristics: Option<ExactRecipientRows>,
    stack_target_types: linear::IdMap<(u16, u16)>,
    stack_spell_lookups: Option<StackSpellLookups>,
    creature_type_rows: Option<ExactRecipientRows>,
    type_providers: Option<Rc<characteristic_layers::TypeProviders>>,
    face_down: Option<linear::IdIndex>,
    masked_copy_recipes: Option<linear::IdIndex>,
    provider_times: Option<linear::IdIndex>,
    melded_permanents: Option<linear::IdIndex>,
    returned_auras: Option<linear::IdIndex>,
    temporary_copies: Option<linear::IdIndex>,
    borrowed_links: Option<Rc<borrowed_activations::LinkIndex>>,
    source_slots: Option<linear::IdMap<Vec<usize>>>,
    borrowed_uses: Option<Rc<Uses>>,
    acquisitions: Option<Rc<linear::IdMap<graveyard_borrowing::History>>>,
    donors: linear::IdMap<Option<Rc<Vec<CardId>>>>,
    crewed: Option<linear::IdSet>,
    plain_crew: [Option<Option<Rc<crew::PlainCrewPreflight>>>; 2],
    resolution_offers: Option<linear::IdSet>,
    exile_permission_ranges: Option<Vec<std::ops::Range<usize>>>,
    graveyard_entries: Option<linear::IdSet>,
    ordinary_graveyard_plays: Option<Vec<usize>>,
    battlefield_graveyard_entries: Option<linear::IdSet>,
    ignores_defender: Option<linear::IdSet>,
    cannot_block: Option<linear::IdSet>,
    static_combat_requirements: Option<Rc<combat_restrictions::StaticCombatRequirements>>,
    static_block_rules: Option<Rc<blocking::StaticBlockRules>>,
    flying_attack_restrictions: Option<FlyingAttackRestrictions>,
    target_cost_index: [Option<Rc<target_costs::TargetCostIndex>>; 4],
    contributors: Option<Rc<characteristic_query::ContributorProviders>>,
    damage_prohibitions: Option<DamageProhibitions>,
    player_damage_recipients: Option<Rc<linear::IdMap<u8>>>,
    creature_subtype_sources: Option<Rc<CreatureSubtypeSources>>,
    attacked: Option<linear::IdSet>,
    activated: Option<linear::IdSet>,
    blocked: Option<linear::IdSet>,
    blocked_this_combat: Option<linear::IdSet>,
    zombie_block_opponents: Option<linear::IdSet>,
    exile: Option<Rc<linked_choices::ExileIndex>>,
    foretold: Option<Vec<usize>>,
    plotted: Option<Vec<usize>>,
    crew_contributors: Option<(ObjectRef, linear::IdSet)>,
    saddle_contributors: Option<(ObjectRef, linear::IdSet)>,
    creature_counter_presence: Vec<(CounterKind, bool)>,
}
thread_local! {
    static MENU: RefCell<Option<Layers>> = const { RefCell::new(None) };
    static PAYMENT: RefCell<Option<Layers>> = const { RefCell::new(None) };
    static CAST: RefCell<Option<Layers>> = const { RefCell::new(None) };
}
type Scope = &'static std::thread::LocalKey<RefCell<Option<Layers>>>;
impl LayerOwner {
    fn scope(self) -> Scope {
        match self {
            Self::Board(_) => &MENU,
            Self::Funding(_) => &PAYMENT,
            Self::Cast { .. } => &CAST,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn during_visit<T>(
    world: &(impl CharacteristicWorld + ?Sized),
    visit: impl FnOnce() -> T,
) -> T {
    let Some(owner) = world.layer_owner() else {
        return visit();
    };
    let scope = owner.scope();
    if scope.with_borrow(|current| current.as_ref().is_some_and(|layers| layers.owner == owner)) {
        return visit();
    }
    struct Restore(Scope, Option<Layers>);
    impl Drop for Restore {
        fn drop(&mut self) {
            self.0.set(self.1.take());
        }
    }
    let _scope = Restore(
        scope,
        scope.replace(Some(Layers {
            owner,
            needed: None,
            removal: None,
            face_up_removals: None,
            opponent_face_up_prohibited: None,
            priority_sources: None,
            ordinary: None,
            inherited: None,
            controlled_subtypes: Vec::new(),
            cross_zone_creature_subtypes: [None; 2],
            owned_vampire_madness: [None; 2],
            cycling_cards_in_graveyard: [None; 2],
            graveyard_card_types: None,
            graveyard_card_colors: None,
            colorless_creatures: None,
            named_land_effects: None,
            activation_locks: None,
            attachment_costs: None,
            convoke_grants: None,
            filtered_counts: Vec::new(),
            devotion: Vec::new(),
            noncreature_artifact_mana_values: None,
            hand_card_counts: None,
            hand_kinds: None,
            land_play_available: [None; 2],
            controlled_creature_powers: [None, None],
            zero_cycling_mana: [None; 2],
            controlled_land_mana_types: [None; 2],
            noncreature_cast_limits: [None; 2],
            static_cast_restrictions: [None; 2],
            static_cast_timing_filters: [None, None],
            spell_taxes: None,
            source_cast_name_bans: [None, None],
            legendary_cast_enablers: [None; 2],
            controlled_planeswalker_loyalty_twice: [None; 2],
            planeswalker_loyalty_blocked: None,
            enchanted_activation_prohibitions: None,
            graveyard_activations_blocked: None,
            legendary_grants: None,
            mox_color_facts: None,
            return_linked_exile_counts: None,
            linked_exile_mana_values: None,
            attackers: None,
            blockers: None,
            block_pairs: None,
            blockers_by_attacker: None,
            entries: None,
            turn_entries: None,
            recipes: None,
            named_counters: None,
            attachments: None,
            recipient_grants: None,
            animations_by_recipient: None,
            characteristic_attachments: None,
            source_linked_characteristics: None,
            stack_target_types: linear::IdMap::default(),
            stack_spell_lookups: None,
            creature_type_rows: None,
            type_providers: None,
            face_down: None,
            masked_copy_recipes: None,
            provider_times: None,
            melded_permanents: None,
            returned_auras: None,
            temporary_copies: None,
            borrowed_links: None,
            source_slots: None,
            borrowed_uses: None,
            acquisitions: None,
            donors: linear::IdMap::default(),
            crewed: None,
            plain_crew: [None, None],
            resolution_offers: None,
            exile_permission_ranges: None,
            graveyard_entries: None,
            ordinary_graveyard_plays: None,
            battlefield_graveyard_entries: None,
            ignores_defender: None,
            cannot_block: None,
            static_combat_requirements: None,
            static_block_rules: None,
            flying_attack_restrictions: None,
            target_cost_index: Default::default(),
            contributors: None,
            damage_prohibitions: None,
            player_damage_recipients: None,
            creature_subtype_sources: None,
            attacked: None,
            activated: None,
            blocked: None,
            blocked_this_combat: None,
            zombie_block_opponents: None,
            exile: None,
            foretold: None,
            plotted: None,
            crew_contributors: None,
            saddle_contributors: None,
            creature_counter_presence: Vec::new(),
        })),
    );
    visit()
}

/// Borrow an indexed stack while freezing the pre-event views of the spells
/// in one move. Restore the previous scope before any zone move commits.
pub(super) fn during_stack_spell_lookup<T>(game: &Game, read: impl FnOnce() -> T) -> T {
    struct Restore<'a>(&'a Game, Option<StackSpellLookups>);
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            current(self.0, |layers| layers.stack_spell_lookups = self.1.take());
        }
    }

    during_visit(game, || {
        let mut slots = linear::IdIndex::default();
        for (index, item) in legality_work::rows(&game.state.stack).iter().enumerate() {
            legality_work::stack_spell_batch_rows(1);
            if item.kind == StackKind::Spell
                && let Some(source) = item.source
            {
                slots.insert(u128::from(source.id), index);
            }
        }
        let marks = game.stack_exile_on_exit_marks();
        legality_work::stack_spell_batch_rows(marks.len());
        let lookup = StackSpellLookups {
            slots,
            exile_on_exit: linear::IdSet::objects(marks),
        };
        let previous = current(game, |layers| layers.stack_spell_lookups.replace(lookup)).flatten();
        let _restore = Restore(game, previous);
        read()
    })
}

pub(super) fn stack_spell_slot(game: &Game, card: CardId) -> Option<Option<usize>> {
    current(game, |layers| {
        layers
            .stack_spell_lookups
            .as_ref()
            .map(|lookup| lookup.slots.get(u128::from(card)))
    })
    .flatten()
}

pub(super) fn stack_exile_on_exit_mark(game: &Game, object: ObjectRef) -> Option<bool> {
    current(game, |layers| {
        layers.stack_spell_lookups.as_ref().map(|lookup| {
            lookup
                .exile_on_exit
                .contains(linear::identity(Some(object)))
        })
    })
    .flatten()
}

fn current<W: CharacteristicWorld + ?Sized, T>(
    world: &W,
    use_layers: impl FnOnce(&mut Layers) -> T,
) -> Option<T> {
    current_owner(world.layer_owner()?, use_layers)
}

/// Retain the producer lists only on this immutable board, never on a
/// projected payment or a copy of the game. Build them outside the TLS borrow.
pub(super) fn priority_sources(game: &Game) -> Option<Rc<funding::PrioritySources>> {
    current(game, |layers| {
        Rc::clone(layers.priority_sources.get_or_insert_with(Default::default))
    })
}

fn current_owner<T>(owner: LayerOwner, use_layers: impl FnOnce(&mut Layers) -> T) -> Option<T> {
    owner.scope().with_borrow_mut(|active| {
        active
            .as_mut()
            .filter(|view| view.owner == owner)
            .map(use_layers)
    })
}

#[derive(Clone, Copy, Default)]
pub(super) struct FlyingAttackRestrictions {
    pub players: u8,
    pub planeswalkers: u8,
    pub forbid_flying_blockers: u8,
    // A nonflying attacker must satisfy every provider's current landwalk word.
    pub required_landwalk: u8,
}

pub(super) fn flying_attack_restrictions(game: &Game) -> FlyingAttackRestrictions {
    if let Some(rules) = current(game, |layers| layers.flying_attack_restrictions).flatten() {
        return rules;
    }
    let player_or_planeswalker = |fragment: &StaticAbilityFragment| {
        matches!(
            fragment,
            StaticAbilityFragment::FlyingCannotAttackControllerOrPlaneswalkers
        )
    };
    let player_only = |fragment: &StaticAbilityFragment| {
        matches!(fragment, StaticAbilityFragment::FlyingCombatRestriction)
    };
    let query = std::cell::LazyCell::new(|| game.characteristic_query());
    let mut rules = FlyingAttackRestrictions::default();
    for &id in game.static_sources() {
        #[cfg(feature = "test-support")]
        legality_work::flying_attack_provider_row();
        let object = game.object(id);
        if object.zone != Zone::Battlefield {
            continue;
        }
        let seat = 1 << object.controller.index();
        let has_printed_fragment = |matches: fn(&StaticAbilityFragment) -> bool| {
            game.definition(id).static_fragments().any(matches)
                && query.continuous_fragment_available(id, matches)
        };
        if rules.planeswalkers & seat == 0 && has_printed_fragment(player_or_planeswalker) {
            rules.players |= seat;
            rules.planeswalkers |= seat;
        }
        if rules.forbid_flying_blockers & seat == 0 && has_printed_fragment(player_only) {
            rules.players |= seat;
            rules.forbid_flying_blockers |= seat;
        }
        if has_printed_fragment(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::AttackersRequireFlyingOrIslandwalk
            )
        }) {
            let word = object
                .text_changes
                .land_type(crate::cards::BasicLandType::Island);
            rules.required_landwalk |= 1 << word.index();
        }
    }
    current(game, |layers| {
        layers.flying_attack_restrictions = Some(rules)
    });
    rules
}

/// Scope of each prohibition in one immutable damage sample. The dealer
/// can differ between hits, so retain the controller of each combat grant.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(super) struct DamageProhibitions {
    pub all: bool,
    combat: bool,
    creatures: [bool; 2],
}

impl DamageProhibitions {
    pub(super) fn allows_prevention(self, event: &DamageEvent) -> bool {
        event.preventable
            && !self.all
            && !(event.combat
                && (self.combat
                    || self.creatures[event.source.controller.index()]
                        && event.source.facts.is_creature()))
    }
}

pub(super) fn damage_prohibitions(game: &Game) -> DamageProhibitions {
    if let Some(rules) = current(game, |layers| layers.damage_prohibitions).flatten() {
        return rules;
    }
    let mut rules = DamageProhibitions {
        all: game.state.damage_prevention_prohibited
            || game.scheduled_damage_prevention_prohibited(),
        ..Default::default()
    };
    if !rules.all {
        let query = std::cell::LazyCell::new(|| game.characteristic_query());
        'providers: for &id in legality_work::rows(&game.state.static_sources) {
            legality_work::damage_prohibition_provider_row();
            let object = &game.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            for (slot, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let active = match fragment {
                        StaticAbilityFragment::DamageCantBePrevented => &mut rules.all,
                        StaticAbilityFragment::CombatDamageCantBePrevented => &mut rules.combat,
                        StaticAbilityFragment::ControlledCreatureCombatDamageCantBePrevented => {
                            &mut rules.creatures[object.controller.index()]
                        }
                        _ => continue,
                    };
                    if !*active
                        && query.continuous_group_available(game.object_ref(id), slot, group)
                    {
                        *active = true;
                    }
                    if rules.all {
                        break 'providers;
                    }
                }
            }
        }
    }
    current(game, |layers| layers.damage_prohibitions = Some(rules));
    rules
}

/// Candidate locations only. Collect outside the layer borrow since reading
/// copy recipes can itself access the current immutable world's indexes.
pub(super) fn contributor_providers<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<characteristic_query::ContributorProviders>> {
    if let Some(index) = current(world, |layers| layers.contributors.clone())? {
        return Some(index);
    }
    let index = characteristic_query::ContributorProviders::new(world);
    current(world, |layers| {
        layers.contributors = Some(Rc::clone(&index))
    });
    Some(index)
}

pub(super) fn target_cost_index(game: &Game, actor: Player) -> Rc<target_costs::TargetCostIndex> {
    target_cost_index_for_spell(game, actor, None)
}

/// The only spell-specific price class in this index is instant or sorcery.
/// Abilities and other spells share the ordinary rates for this seat.
pub(super) fn target_cost_index_for_spell(
    game: &Game,
    actor: Player,
    spell: Option<Card>,
) -> Rc<target_costs::TargetCostIndex> {
    let instant_sorcery = spell.is_some_and(|card| CastFilter::InstantSorcery.matches(card));
    let seat = actor.index() + 2 * usize::from(instant_sorcery);
    if let Some(taxes) = current(game, |layers| layers.target_cost_index[seat].clone()).flatten() {
        return taxes;
    }
    let taxes = Rc::new(target_costs::TargetCostIndex::new(
        game,
        actor,
        instant_sorcery,
    ));
    current(game, |layers| {
        layers.target_cost_index[seat] = Some(Rc::clone(&taxes));
    });
    taxes
}

#[cfg(feature = "test-support")]
thread_local! {
    static CREATURE_SUBTYPE_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CREATURE_GRANT_ROWS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_creature_subtype_provider_rows() -> usize {
        CREATURE_SUBTYPE_PROVIDER_ROWS.replace(0)
    }

    /// Layer-six candidates examined and qualifying provider-recipient pairs.
    pub fn take_creature_grant_rows() -> (usize, usize) {
        CREATURE_GRANT_ROWS.replace((0, 0))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CreatureSubtypeSource {
    pub card: CardId,
    order: usize,
    pub universal: Option<(usize, usize)>,
}

#[derive(Clone, Copy)]
struct UniversalCreatureSubtypeSource {
    source: CreatureSubtypeSource,
    timestamp: u64,
}

struct CreatureSubtypeSources {
    sources: [Vec<CreatureSubtypeSource>; 2],
    latest_universal: [Option<UniversalCreatureSubtypeSource>; 2],
    last_universal: [Option<CreatureSubtypeSource>; 2],
    reads_noncreature_subtypes: [bool; 2],
}

fn creature_subtype_sources_for_world<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<CreatureSubtypeSources> {
    // A characteristic query and a tap overlay preserve the static
    // inventory, controllers, entry choices and provider timestamps. Only
    // share this list, never the result of applying it to a recipient.
    let owner = world.characteristic_row_owner();
    owner
        .and_then(|owner| current_owner(owner, |layers| layers.creature_subtype_sources.clone()))
        .flatten()
        .unwrap_or_else(|| {
            let mut facts = CreatureSubtypeSources {
                sources: Default::default(),
                latest_universal: [None; 2],
                last_universal: [None; 2],
                reads_noncreature_subtypes: [false; 2],
            };
            for (order, &id) in world.static_sources().iter().enumerate() {
                let object = world.object(id);
                if object.zone != Zone::Battlefield {
                    continue;
                }
                let seat = object.controller.index();
                let mut provides_creature_type = [false; 2];
                let mut provider_timestamp = None;
                for (group_index, group) in object.card.static_ability_groups().iter().enumerate() {
                    for (fragment_index, fragment) in group.fragments.iter().enumerate() {
                        use StaticAbilityFragment::*;
                        match *fragment {
                            ControlledCreatureSubtype {
                                required_subtype, ..
                            } => {
                                provides_creature_type[seat] = true;
                                if let Some(name) = required_subtype
                                    && crate::cards::CreatureType::from_name(name).is_none()
                                {
                                    facts.reads_noncreature_subtypes[seat] = true;
                                }
                            }
                            AllCreatureSubtypesAcrossZones
                                if entry_modes::group_enabled(
                                    world,
                                    world.reference(id),
                                    group,
                                ) =>
                            {
                                let timestamp = *provider_timestamp.get_or_insert_with(|| {
                                    provider_time(world, world.reference(id))
                                        .or_rollback("registered type provider timestamp")
                                });
                                let source = CreatureSubtypeSource {
                                    card: id,
                                    order,
                                    universal: Some((group_index, fragment_index)),
                                };
                                if facts.latest_universal[seat]
                                    .is_none_or(|prior| prior.timestamp <= timestamp)
                                {
                                    facts.latest_universal[seat] =
                                        Some(UniversalCreatureSubtypeSource { source, timestamp });
                                }
                                facts.last_universal[seat] = Some(source);
                            }
                            OpposingCreatureSubtype(_) => {
                                provides_creature_type[object.controller.other().index()] = true;
                            }
                            ControlledCreatureWithCounterSubtype { .. }
                            | ChosenCreatureSubtypeAcrossZones
                            | ControlledForeignOwnedCreatureSubtype(_) => {
                                provides_creature_type[seat] = true;
                            }
                            _ => (),
                        }
                    }
                }
                for (seat, provides) in provides_creature_type.into_iter().enumerate() {
                    if provides {
                        facts.sources[seat].push(CreatureSubtypeSource {
                            card: id,
                            order,
                            universal: None,
                        });
                    }
                }
            }
            let facts = Rc::new(facts);
            if let Some(owner) = owner {
                current_owner(owner, |layers| {
                    layers.creature_subtype_sources = Some(Rc::clone(&facts));
                });
            }
            facts
        })
}

pub(super) fn creature_subtypes_need_full_types<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
) -> bool {
    creature_subtype_sources_for_world(world).reads_noncreature_subtypes[controller.index()]
}

pub(super) fn creature_subtype_sources<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    creature_since: impl FnOnce() -> u64,
) -> impl Iterator<Item = CreatureSubtypeSource> {
    let sources = creature_subtype_sources_for_world(world);
    let seat = controller.index();
    // Replacing the creature types with all of them erases earlier creature
    // subtype additions. If every All effect waits for the same animation,
    // its last source in the original traversal wins the timestamp tie.
    let mut universal = sources.latest_universal[seat].map(|latest| {
        let last = sources.last_universal[seat].or_rollback("latest All source has a position");
        if latest.source != last && latest.timestamp <= creature_since() {
            last
        } else {
            latest.source
        }
    });
    let mut next = 0;
    std::iter::from_fn(move || {
        let source = sources.sources[seat].get(next).copied();
        let entry = if let Some(all) = universal
            && source.is_none_or(|source| source.order >= all.order)
        {
            universal = None;
            next += usize::from(source.is_some_and(|source| source.order == all.order));
            all
        } else {
            next += 1;
            source?
        };
        #[cfg(feature = "test-support")]
        CREATURE_SUBTYPE_PROVIDER_ROWS.set(CREATURE_SUBTYPE_PROVIDER_ROWS.get().saturating_add(1));
        legality_work::charge(1);
        Some(entry)
    })
}

pub(super) fn static_combat_requirements(
    game: &Game,
) -> Rc<combat_restrictions::StaticCombatRequirements> {
    if let Some(rules) = current(game, |layers| layers.static_combat_requirements.clone()).flatten()
    {
        return rules;
    }
    let rules = Rc::new(combat_restrictions::StaticCombatRequirements::new(game));
    current(game, |layers| {
        layers.static_combat_requirements = Some(Rc::clone(&rules));
    });
    rules
}

pub(super) fn static_block_rules(game: &Game) -> Rc<blocking::StaticBlockRules> {
    if let Some(rules) = current(game, |layers| layers.static_block_rules.clone()).flatten() {
        return rules;
    }
    let rules = Rc::new(blocking::StaticBlockRules::new(game));
    current(game, |layers| {
        layers.static_block_rules = Some(Rc::clone(&rules));
    });
    rules
}

/// Reuse physical links in an immutable battlefield query. A projected entry
/// may have additional providers and therefore uses its own source inventory.
pub(super) fn equipped<W: CharacteristicWorld + ?Sized>(world: &W, recipient: ObjectRef) -> bool {
    if !world.has_attachment_sources() {
        return false;
    }
    if matches!(world.layer_owner(), Some(LayerOwner::Board(_))) && current(world, |_| ()).is_some()
    {
        return attached_objects(world, recipient).any(|source| world.is_equipment(source));
    }
    world
        .attachment_sources()
        .iter()
        .any(|&source| world.equipment_attached_to(source, recipient))
}

/// Index only the physical links during this immutable world visit. Callers
/// still evaluate each attachment's current types in their own layer.
pub(super) fn attached_objects<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = CardId> + '_ {
    // Wrappers such as a characteristic query preserve exact attachment links
    // even though their ability evaluation must remain distinct.
    let owner = world.characteristic_row_owner();
    let index = owner
        .and_then(|owner| current_owner(owner, |layers| layers.attachments.clone()))
        .flatten()
        .unwrap_or_else(|| {
            let mut index = linear::IdMap::<Vec<CardId>>::default();
            for (i, _) in world.game().state.objects.rows().enumerate() {
                let id = i as CardId;
                let attachment = world.object(id);
                if attachment.zone == Zone::Battlefield
                    && let Some(target) = attachment.attached_to
                {
                    index.entry(linear::identity(Some(target))).push(id);
                }
            }
            let index = Rc::new(index);
            if let Some(owner) = owner {
                current_owner(owner, |layers| layers.attachments = Some(Rc::clone(&index)));
            }
            index
        });
    let key = linear::identity(Some(recipient));
    let mut next = 0;
    std::iter::from_fn(move || {
        let id = *index.get(key)?.get(next)?;
        next += 1;
        legality_work::charge(1);
        Some(id)
    })
}

/// Immutable row positions, never a cache of layer-six availability. An
/// Equipment activation belongs to the provider while its bonus applies to
/// the bearer, so these two lookups intentionally have different keys.
#[derive(Default)]
pub(super) struct RecipientGrants {
    activations: linear::IdMap<Vec<usize>>,
    controlled_mana: Vec<usize>,
    protection: linear::IdMap<Vec<usize>>,
    stats: linear::IdMap<Vec<usize>>,
    equipment: linear::IdMap<Vec<usize>>,
    combat: linear::IdMap<Vec<usize>>,
}

#[cfg(feature = "test-support")]
thread_local! {
    static RECIPIENT_GRANT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_recipient_grant_rows() -> usize {
        RECIPIENT_GRANT_ROWS.replace(0)
    }
}

pub(super) fn recipient_grants<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<RecipientGrants>> {
    let rows = world
        .game()
        .state
        .self_granted_abilities
        .as_deref()
        .filter(|rows| !rows.is_empty())?;
    let owner = world.characteristic_row_owner();
    if let Some(index) = owner
        .and_then(|owner| current_owner(owner, |layers| layers.recipient_grants.clone()))
        .flatten()
    {
        return Some(index);
    }
    // Build outside the scope borrow. Projections can read other indexes
    // when resolving an Equipment's current attachment.
    #[cfg(feature = "test-support")]
    RECIPIENT_GRANT_ROWS.set(RECIPIENT_GRANT_ROWS.get().saturating_add(rows.len()));
    let mut index = RecipientGrants::default();
    for (position, row) in rows.iter().enumerate() {
        use SelfGrantedAbilityKind::*;
        let key = linear::identity(Some(row.recipient));
        if row.kind.activation().is_some() {
            index.activations.entry(key).push(position);
        }
        match row.kind {
            ControlledPermanentTapMana { .. } => index.controlled_mana.push(position),
            ProtectionFrom(_) => index.protection.entry(key).push(position),
            ControllerHandPower
            | ControllerLandStats
            | SourceCounterStats(_)
            | ControllerArtifactBonus => {
                index.stats.entry(key).push(position);
            }
            EquipAndBoost { .. } => {
                if let Some(host) = world.object(row.recipient.card).attached_to {
                    index
                        .equipment
                        .entry(linear::identity(Some(host)))
                        .push(position);
                }
            }
            AttacksEachCombat | CombatDamageAsUnblocked => index.combat.entry(key).push(position),
            _ => {}
        }
    }
    let index = Rc::new(index);
    if let Some(owner) = owner {
        current_owner(owner, |layers| {
            layers.recipient_grants = Some(Rc::clone(&index))
        });
    }
    Some(index)
}

fn grant_rows(
    game: &Game,
    index: Option<Rc<RecipientGrants>>,
    select: impl Fn(&RecipientGrants) -> Option<&Vec<usize>>,
) -> impl Iterator<Item = &self_granted::Row> {
    let rows = game.state.self_granted_abilities.as_deref();
    let mut next = 0;
    std::iter::from_fn(move || {
        let position = *select(index.as_deref()?)?.get(next)?;
        next += 1;
        rows?.get(position)
    })
}

/// Each activation keeps acquisition order. Duration and ability loss are
/// evaluated by the caller in its own layer or payment projection.
pub(super) fn activation_grants<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: Option<ObjectRef>,
) -> impl Iterator<Item = &self_granted::Row> {
    grant_rows(
        world.game(),
        recipient_grants(world),
        move |index| match recipient {
            Some(_) => index.activations.get(linear::identity(recipient)),
            None => Some(&index.controlled_mana),
        },
    )
}

pub(super) fn combat_grants(
    game: &Game,
    recipient: ObjectRef,
) -> impl Iterator<Item = &self_granted::Row> {
    let key = linear::identity(Some(recipient));
    grant_rows(game, recipient_grants(game), move |index| {
        index.combat.get(key)
    })
}

pub(super) fn stat_grants(
    game: &Game,
    index: Option<Rc<RecipientGrants>>,
    recipient: ObjectRef,
    equipment: bool,
) -> impl Iterator<Item = &self_granted::Row> {
    let key = linear::identity(Some(recipient));
    grant_rows(game, index, move |index| {
        if equipment {
            index.equipment.get(key)
        } else {
            index.stats.get(key)
        }
    })
}

pub(super) fn protection_grants<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = (u64, crate::cards::ProtectionQuality)> + '_ {
    let key = linear::identity(Some(recipient));
    grant_rows(world.game(), recipient_grants(world), move |index| {
        index.protection.get(key)
    })
    .filter_map(move |row| {
        let SelfGrantedAbilityKind::ProtectionFrom(quality) = row.kind else {
            unreachable!()
        };
        row.expires_turn
            .is_none_or(|turn| turn == world.game().state.turn)
            .then_some((row.timestamp, quality))
    })
}

/// The projection owns its own index. Collect outside the borrow since
/// the type providers also use the cached ability timestamp rows.
pub(super) fn type_providers<W: CharacteristicWorld + ?Sized>(
    world: &W,
    collect: impl FnOnce() -> characteristic_layers::TypeProviders,
) -> Rc<characteristic_layers::TypeProviders> {
    let owner = world.characteristic_row_owner();
    if let Some(index) = owner
        .and_then(|owner| current_owner(owner, |layers| layers.type_providers.clone()))
        .flatten()
    {
        return index;
    }
    let index = Rc::new(collect());
    if let Some(owner) = owner {
        current_owner(owner, |layers| {
            layers.type_providers = Some(Rc::clone(&index))
        });
    }
    index
}

/// Many spells can target one permanent. Within an immutable visit read
/// each object's type history at most twice. Creature-only tests need no
/// artifact or land layers. A later full evaluation subsumes that result.
pub(super) fn stack_target_matches<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    kinds: u16,
) -> bool {
    if kinds == 0 {
        return true;
    }
    let key = linear::identity(Some(world.reference(id)));
    if let Some((known, types)) =
        current(world, |layers| layers.stack_target_types.get(key).copied()).flatten()
        && kinds & !known == 0
    {
        return types & kinds != 0;
    }
    let (known, types) = if kinds == 1 {
        (
            1,
            u16::from(characteristic_layers::creature_kind(world, id)),
        )
    } else {
        (u16::MAX, world.kinds(id))
    };
    current(world, |layers| {
        *layers.stack_target_types.entry(key) = (known, types);
    });
    types & kinds != 0
}

pub(super) fn characteristic_attachments<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = ObjectRef> + '_ {
    let rows = world.roles().map(|roles| &roles.characteristic_sources);
    characteristic_rows_for_recipient(
        world,
        recipient,
        rows,
        |layers| &mut layers.characteristic_attachments,
        |source| {
            let object = world.object(source.card);
            if object.zone == Zone::Battlefield && world.reference(source.card) == *source {
                object.attached_to
            } else {
                None
            }
        },
    )
    .copied()
}

pub(super) fn source_linked_characteristics<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = &SourceLinkedEffectView> {
    let rows = world.roles().map(|roles| &roles.source_linked_effects);
    characteristic_rows_for_recipient(
        world,
        recipient,
        rows,
        |layers| &mut layers.source_linked_characteristics,
        |row| Some(row.recipient),
    )
}

/// Preserve row order for equal timestamps. Index membership only; group
/// availability and active durations still use the caller's exact world.
fn characteristic_rows_for_recipient<'a, W: CharacteristicWorld + ?Sized, T>(
    world: &'a W,
    recipient: ObjectRef,
    rows: Option<&'a legality_work::Rows<T>>,
    cache: impl Fn(&mut Layers) -> &mut Option<ExactRecipientRows>,
    recipient_of: impl Fn(&T) -> Option<ObjectRef> + 'a,
) -> impl Iterator<Item = &'a T> {
    let index = rows.filter(|rows| !rows.is_empty()).and_then(|rows| {
        let owner = world.characteristic_row_owner()?;
        if let Some(index) = current_owner(owner, |layers| cache(layers).clone())? {
            return Some(index);
        }
        // Computing exact membership can use other immutable world indexes.
        let mut index = linear::IdMap::<Vec<usize>>::default();
        for (position, row) in rows.iter().enumerate() {
            characteristic_layers::characteristic_relation_rows(1);
            if let Some(object) = recipient_of(row) {
                index.entry(linear::identity(Some(object))).push(position);
            }
        }
        let index = Rc::new(index);
        current_owner(owner, |layers| *cache(layers) = Some(Rc::clone(&index)));
        Some(index)
    });
    let fallback = rows
        .filter(|_| index.is_none())
        .into_iter()
        .flatten()
        .filter(move |row| {
            characteristic_layers::characteristic_relation_rows(1);
            recipient_of(row) == Some(recipient)
        });
    let key = linear::identity(Some(recipient));
    let mut next = 0;
    let indexed = std::iter::from_fn(move || {
        let &position = index.as_ref()?.get(key)?.get(next)?;
        next += 1;
        characteristic_layers::characteristic_relation_rows(1);
        rows?.get(position)
    });
    indexed.chain(fallback)
}

/// Keep the world's row order, including effects with equal timestamps.
pub(super) fn animation_rows<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = &AnimationView> {
    let rows = world.roles().map(|roles| &roles.animations);
    let index = rows.filter(|rows| !rows.is_empty()).and_then(|rows| {
        current_owner(world.characteristic_row_owner()?, |layers| {
            Rc::clone(layers.animations_by_recipient.get_or_insert_with(|| {
                let mut index = linear::IdMap::<Vec<usize>>::default();
                characteristic_layers::animation_reads(rows.len());
                for (position, row) in rows.iter().enumerate() {
                    index
                        .entry(linear::identity(Some(row.object)))
                        .push(position);
                }
                Rc::new(index)
            }))
        })
    });
    let fallback = rows
        .filter(|_| index.is_none())
        .into_iter()
        .flat_map(|rows| {
            characteristic_layers::animation_reads(rows.len());
            rows.iter()
        })
        .filter(move |row| row.object == recipient);
    let key = linear::identity(Some(recipient));
    let mut next = 0;
    let indexed = std::iter::from_fn(move || {
        let &position = index.as_ref()?.get(key)?.get(next)?;
        next += 1;
        characteristic_layers::animation_reads(1);
        rows?.get(position)
    });
    indexed.chain(fallback)
}

/// Reuse an exact recipient index for temporary and permanent subtype rows.
pub(super) fn creature_type_rows<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: ObjectRef,
) -> impl Iterator<Item = &subtypes::CreatureTypesEffectView> {
    characteristic_rows_for_recipient(
        world,
        recipient,
        world.roles().map(|roles| &roles.creature_types),
        |layers| &mut layers.creature_type_rows,
        |row| Some(row.recipient),
    )
}

pub(super) fn convoke_grants<W: CharacteristicWorld + ?Sized>(world: &W) -> convoke::GrantIndex {
    if let Some(found) = current(world, |layers| layers.convoke_grants).flatten() {
        return found;
    }
    let found = during_visit(world, || convoke::GrantIndex::collect(world));
    current(world, |layers| layers.convoke_grants = Some(found));
    found
}

pub(super) fn attachment_costs<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<combat_restrictions::AttachmentCosts>> {
    if !world.has_attachment_sources() {
        return None;
    }
    if let Some(found) = current(world, |layers| layers.attachment_costs.clone()).flatten() {
        return Some(found);
    }
    let found = during_visit(world, || {
        Rc::new(combat_restrictions::AttachmentCosts::collect(world))
    });
    current(world, |layers| {
        layers.attachment_costs = Some(Rc::clone(&found))
    });
    Some(found)
}

pub(super) fn activation_locks<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<entry_choices::ActivationLocks> {
    if let Some(found) = current(world, |layers| layers.activation_locks.clone()).flatten() {
        return found;
    }
    let found = during_visit(world, || {
        Rc::new(entry_choices::ActivationLocks::collect(world))
    });
    current(world, |layers| {
        layers.activation_locks = Some(Rc::clone(&found))
    });
    found
}

pub(super) fn named_land_effects<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<subtypes::NamedLandEffects> {
    if let Some(found) = current(world, |layers| layers.named_land_effects.clone()).flatten() {
        return found;
    }
    let found = during_visit(world, || {
        Rc::new(subtypes::NamedLandEffects::collect(world))
    });
    current(world, |layers| {
        layers.named_land_effects = Some(Rc::clone(&found))
    });
    found
}

#[cfg(feature = "test-support")]
thread_local! {
    static HAND_KIND_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static HAND_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static NAMED_BATTLEFIELD_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_hand_kind_rows() -> usize {
        HAND_KIND_ROWS.replace(0)
    }

    pub fn take_hand_count_rows() -> usize {
        HAND_COUNT_ROWS.replace(0)
    }

    pub fn take_named_battlefield_count_rows() -> usize {
        NAMED_BATTLEFIELD_COUNT_ROWS.replace(0)
    }
}

pub(super) fn land_play_available(
    game: &Game,
    player: Player,
    check: impl FnOnce() -> bool,
) -> bool {
    let seat = player.index();
    if let Some(available) = current(game, |layers| layers.land_play_available[seat]).flatten() {
        return available;
    }
    let available = check();
    current(game, |layers| {
        layers.land_play_available[seat] = Some(available)
    });
    available
}

/// Hand quantities are keyed to the exact Board, Funding or Cast view.
pub(super) fn hand_card_counts<W: CharacteristicWorld + ?Sized>(world: &W) -> [usize; 2] {
    if let Some(counts) = current(world, |layers| layers.hand_card_counts).flatten() {
        return counts;
    }
    let len = world.game().state.objects.len();
    legality_work::charge(len);
    #[cfg(feature = "test-support")]
    HAND_COUNT_ROWS.set(HAND_COUNT_ROWS.get() + len);
    let mut counts = [0; 2];
    for index in 0..len {
        let object = world.object(index as CardId);
        if object.zone == Zone::Hand && object.is_card() {
            counts[object.owner.index()] += 1;
        }
    }
    current(world, |layers| layers.hand_card_counts = Some(counts));
    counts
}

/// Cache once per action traversal even if several spells have a hand guard.
pub(super) fn hand_kinds(world: &Game, player: Player) -> u16 {
    if let Some(kinds) = current(world, |layers| layers.hand_kinds).flatten() {
        return kinds[player.index()];
    }
    #[cfg(feature = "test-support")]
    HAND_KIND_ROWS.set(HAND_KIND_ROWS.get() + world.state.objects.len());
    let mut kinds = [0; 2];
    for (index, object) in world.state.objects.rows().enumerate() {
        if object.zone == Zone::Hand && object.is_card() {
            kinds[object.owner.index()] |= world.current_kinds(index as CardId);
        }
    }
    current(world, |layers| layers.hand_kinds = Some(kinds));
    kinds[player.index()]
}

#[derive(Default)]
struct ControlledCreaturePowers {
    ordered: Vec<i128>,
    by_object: linear::IdMap<i128>,
}

pub(super) fn controlled_creature_power_at_least(
    game: &Game,
    player: Player,
    exclude: Option<ObjectRef>,
    minimum: i32,
) -> usize {
    let minimum = i128::from(minimum);
    if current(game, |_| ()).is_none() {
        return game.characteristic_query().controlled_creature_power_count(
            player,
            exclude,
            minimum..,
        );
    }
    let seat = player.index();
    let powers = current(game, |layers| {
        layers.controlled_creature_powers[seat].clone()
    })
    .flatten()
    .unwrap_or_else(|| {
        let query = game.characteristic_query().with_stat_provider_index();
        let mut powers = ControlledCreaturePowers::default();
        for (index, object) in game.state.objects.iter().enumerate() {
            let id = index as CardId;
            if object.zone != Zone::Battlefield
                || object.controller != player
                || query.kinds(id) & 1 == 0
            {
                continue;
            }
            let power = query.stats(id).power;
            powers.ordered.push(power);
            let key = linear::identity(Some(query.object_ref(id)));
            *powers.by_object.entry(key) = power;
        }
        linear::order(&mut powers.ordered, |&power| (power as u128) ^ (1 << 127));
        let powers = Rc::new(powers);
        current(game, |layers| {
            layers.controlled_creature_powers[seat] = Some(Rc::clone(&powers))
        });
        powers
    });
    let below = powers.ordered.partition_point(|&power| power < minimum);
    let excludes_source = exclude.is_some_and(|source| {
        powers
            .by_object
            .get(linear::identity(Some(source)))
            .is_some_and(|&power| power >= minimum)
    });
    powers.ordered.len() - below - usize::from(excludes_source)
}

pub(super) fn plain_crew_preflight(
    game: &Game,
    actor: Player,
) -> Option<Rc<crew::PlainCrewPreflight>> {
    let seat = actor.index();
    if let Some(preflight) = current(game, |layers| layers.plain_crew[seat].clone()).flatten() {
        return preflight;
    }
    let preflight = crew::PlainCrewPreflight::new(game, actor).map(Rc::new);
    current(game, |layers| {
        layers.plain_crew[seat] = Some(preflight.clone());
    });
    preflight
}

pub(super) fn graveyard_card_types<W: CharacteristicWorld + ?Sized>(
    world: &W,
    compute: impl FnOnce() -> stat_values::GraveyardCardTypes,
) -> stat_values::GraveyardCardTypes {
    if let Some(types) = current(world, |layers| layers.graveyard_card_types).flatten() {
        return types;
    }
    let types = compute();
    current(world, |layers| layers.graveyard_card_types = Some(types));
    types
}

#[cfg(feature = "test-support")]
thread_local! {
    static GRAVEYARD_COLOR_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_graveyard_color_rows() -> usize {
        GRAVEYARD_COLOR_ROWS.replace(0)
    }
}

pub(super) fn colorless_creatures<W: CharacteristicWorld + ?Sized>(world: &W) -> [usize; 2] {
    during_visit(world, || {
        if let Some(counts) = current(world, |layers| layers.colorless_creatures).flatten() {
            return counts;
        }
        let mut counts = [0; 2];
        let count = world.game().state.objects.len();
        legality_work::charge(count);
        for id in 0..count {
            let id = id as CardId;
            let object = world.object(id);
            if object.zone == Zone::Battlefield
                && world.kinds(id) & crate::cards::CREATURE_KIND != 0
                && world.colors(id) == 0
            {
                counts[object.controller.index()] += 1;
            }
        }
        current(world, |layers| layers.colorless_creatures = Some(counts));
        counts
    })
}

pub(super) fn graveyard_card_colors<W: CharacteristicWorld + ?Sized>(world: &W) -> [u8; 2] {
    during_visit(world, || {
        if let Some(colors) = current(world, |layers| layers.graveyard_card_colors).flatten() {
            return colors;
        }
        let mut colors = [0; 2];
        let count = world.game().state.objects.len();
        legality_work::charge(count);
        #[cfg(feature = "test-support")]
        GRAVEYARD_COLOR_ROWS.set(GRAVEYARD_COLOR_ROWS.get().saturating_add(count));
        for id in 0..count {
            let id = id as CardId;
            let object = world.object(id);
            if object.zone == Zone::Graveyard && object.is_card() {
                colors[object.owner.index()] |= world.colors(id) & 0b1_1111;
            }
        }
        current(world, |layers| layers.graveyard_card_colors = Some(colors));
        colors
    })
}

/// Share a source-independent count across providers in this one world.
/// The callback reads effective types and names, which may query other layers.
pub(super) fn filtered_count<W: CharacteristicWorld + ?Sized>(
    world: &W,
    filter: CountFilter,
    controller: Player,
    name: Option<&'static str>,
    count: impl FnOnce() -> usize,
) -> usize {
    if let Some(found) = current(world, |layers| {
        legality_work::rows(&layers.filtered_counts)
            .iter()
            .find(|row| row.filter == filter && row.controller == controller && row.name == name)
            .map(|row| row.value)
    })
    .flatten()
    {
        return found;
    }
    #[cfg(feature = "test-support")]
    if name.is_some() {
        NAMED_BATTLEFIELD_COUNT_ROWS
            .set(NAMED_BATTLEFIELD_COUNT_ROWS.get() + world.game().state.objects.len());
    }
    let value = count();
    current(world, |layers| {
        layers.filtered_counts.push(FilteredCount {
            filter,
            controller,
            name,
            value,
        });
    });
    value
}

/// Earlier-layer devotion is independent of the permanent whose type is being tested.
pub(super) fn devotion<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    colors: u8,
    compute: impl FnOnce() -> u64,
) -> u64 {
    if let Some(value) = current(world, |layers| {
        legality_work::rows(&layers.devotion)
            .iter()
            .find(|&&(player, mask, _)| player == controller && mask == colors)
            .map(|&(_, _, value)| value)
    })
    .flatten()
    {
        return value;
    }
    let value = compute();
    current(world, |layers| {
        layers.devotion.push((controller, colors, value))
    });
    value
}

pub(super) fn noncreature_artifact_mana_values<W: CharacteristicWorld + ?Sized>(
    world: &W,
    compute: impl FnOnce() -> [i128; 2],
) -> [i128; 2] {
    if let Some(totals) = current(world, |layers| layers.noncreature_artifact_mana_values).flatten()
    {
        return totals;
    }
    let totals = compute();
    current(world, |layers| {
        layers.noncreature_artifact_mana_values = Some(totals)
    });
    totals
}

pub(super) fn cycling_cards_in_graveyard<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    count: impl FnOnce() -> usize,
) -> usize {
    let index = player.index();
    if let Some(value) = current(world, |layers| layers.cycling_cards_in_graveyard[index]).flatten()
    {
        return value;
    }
    let value = count();
    current(world, |layers| {
        layers.cycling_cards_in_graveyard[index] = Some(value)
    });
    value
}

#[cfg(feature = "test-support")]
thread_local! {
    static CREATURE_COUNTER_PRESENCE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_creature_counter_presence_rows() -> usize {
        CREATURE_COUNTER_PRESENCE_ROWS.replace(0)
    }
}

pub(super) fn any_creature_has_counter<W: CharacteristicWorld + ?Sized>(
    world: &W,
    counter: CounterKind,
) -> bool {
    if let Some(found) = current(world, |layers| {
        layers
            .creature_counter_presence
            .iter()
            .find_map(|&(kind, found)| (kind == counter).then_some(found))
    })
    .flatten()
    {
        return found;
    }
    let found = (0..world.game().state.objects.len()).any(|id| {
        #[cfg(feature = "test-support")]
        CREATURE_COUNTER_PRESENCE_ROWS.set(CREATURE_COUNTER_PRESENCE_ROWS.get() + 1);
        legality_work::relation_reads(1);
        let id = id as CardId;
        world.object(id).zone == Zone::Battlefield
            && world.counter_count(id, counter) > 0
            && world.kinds(id) & 1 != 0
    });
    current(world, |layers| {
        layers.creature_counter_presence.push((counter, found));
    });
    found
}

pub(super) fn cross_zone_creature_subtypes<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    collect: impl FnOnce() -> (bool, subtypes::CreatureTypeSet),
) -> (bool, subtypes::CreatureTypeSet) {
    let index = player.index();
    if let Some(types) =
        current(world, |layers| layers.cross_zone_creature_subtypes[index]).flatten()
    {
        return types;
    }
    let types = collect();
    current(world, |layers| {
        layers.cross_zone_creature_subtypes[index] = Some(types)
    });
    types
}

pub(super) fn owned_vampire_madness<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    collect: impl FnOnce() -> bool,
) -> bool {
    let index = player.index();
    if let Some(Some(found)) = current(world, |layers| layers.owned_vampire_madness[index]) {
        return found;
    }
    let found = collect();
    current(world, |layers| {
        layers.owned_vampire_madness[index] = Some(found)
    });
    found
}

pub(super) fn controlled_land_mana_types<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    collect: impl FnOnce() -> [u8; 3],
) -> [u8; 3] {
    let player = controller.index();
    if let Some(Some(types)) = current(world, |layers| layers.controlled_land_mana_types[player]) {
        return types;
    }
    let types = collect();
    current(world, |layers| {
        layers.controlled_land_mana_types[player] = Some(types)
    });
    types
}

/// The derivation can look at other cached layers, so leave the cache borrow
/// before making that query.
pub(super) fn noncreature_cast_limit(
    game: &Game,
    actor: Player,
    compute: impl FnOnce() -> cast_permissions::NoncreatureCastLimit,
) -> cast_permissions::NoncreatureCastLimit {
    if let Some(limit) =
        current(game, |scope| scope.noncreature_cast_limits[actor.index()]).flatten()
    {
        return limit;
    }
    let limit = compute();
    current(game, |scope| {
        scope.noncreature_cast_limits[actor.index()] = Some(limit)
    });
    limit
}

/// All candidates in one visit see the same source availability and cast history.
pub(super) fn static_cast_timing_filters(
    game: &Game,
    actor: Player,
    collect: impl FnOnce() -> Vec<CastFilter>,
) -> Rc<Vec<CastFilter>> {
    if let Some(rows) = current(game, |layers| {
        layers.static_cast_timing_filters[actor.index()].clone()
    })
    .flatten()
    {
        return rows;
    }
    let rows = Rc::new(collect());
    current(game, |layers| {
        layers.static_cast_timing_filters[actor.index()] = Some(rows.clone());
    });
    rows
}

pub(super) fn static_cast_restrictions(
    game: &Game,
    actor: Player,
    collect: impl FnOnce() -> cast_permissions::StaticCastRestrictions,
) -> cast_permissions::StaticCastRestrictions {
    let index = actor.index();
    if let Some(restrictions) =
        current(game, |scope| scope.static_cast_restrictions[index]).flatten()
    {
        return restrictions;
    }
    let restrictions = collect();
    current(game, |scope| {
        scope.static_cast_restrictions[index] = Some(restrictions)
    });
    restrictions
}

pub(super) fn spell_taxes(
    game: &Game,
    collect: impl FnOnce() -> spell_costs::StaticSpellTaxes,
) -> Rc<spell_costs::StaticSpellTaxes> {
    if let Some(taxes) = current(game, |scope| scope.spell_taxes.clone()).flatten() {
        return taxes;
    }
    let taxes = Rc::new(collect());
    current(game, |scope| scope.spell_taxes = Some(Rc::clone(&taxes)));
    taxes
}

/// Resolve active named sources and exile identities once; each spell tests its own face name.
pub(super) fn source_cast_name_bans(
    game: &Game,
    actor: Player,
    collect: impl FnOnce() -> cast_permissions::SourceCastNameBans,
) -> Rc<cast_permissions::SourceCastNameBans> {
    let index = actor.index();
    if let Some(names) = current(game, |scope| scope.source_cast_name_bans[index].clone()).flatten()
    {
        return names;
    }
    during_visit(game, || {
        let names = Rc::new(collect());
        current(game, |scope| {
            scope.source_cast_name_bans[index] = Some(names.clone())
        });
        names
    })
}

pub(super) fn zero_cycling_mana_available(game: &Game, player: Player) -> bool {
    let seat = player.index();
    if let Some(available) = current(game, |layers| layers.zero_cycling_mana[seat]).flatten() {
        return available;
    }
    let hand_size = std::cell::LazyCell::new(|| game.hand_card_counts()[seat]);
    let available = game.state.static_sources.iter().any(|&id| {
        game.state.objects[id as usize].controller == player
            && game.active_rule_fragment(id, |fragment| {
                matches!(fragment, StaticAbilityFragment::CyclingZeroManaAtHandSize(minimum)
                    if *hand_size >= usize::from(*minimum))
            })
    });
    current(game, |layers| {
        layers.zero_cycling_mana[seat] = Some(available)
    });
    available
}

pub(super) fn legendary_cast_enabler(
    game: &Game,
    actor: Player,
    compute: impl FnOnce() -> bool,
) -> bool {
    if let Some(present) =
        current(game, |scope| scope.legendary_cast_enablers[actor.index()]).flatten()
    {
        return present;
    }
    let present = compute();
    current(game, |scope| {
        scope.legendary_cast_enablers[actor.index()] = Some(present)
    });
    present
}

/// Static loyalty permission depends on the controller and this exact world.
pub(super) fn controlled_planeswalker_loyalty_twice<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    compute: impl FnOnce() -> bool,
) -> bool {
    let seat = controller.index();
    if let Some(present) = current(world, |layers| {
        layers.controlled_planeswalker_loyalty_twice[seat]
    })
    .flatten()
    {
        return present;
    }
    let present = compute();
    current(world, |layers| {
        layers.controlled_planeswalker_loyalty_twice[seat] = Some(present);
    });
    present
}

/// A global loyalty restriction is shared across both seats in this world.
pub(super) fn planeswalker_loyalty_blocked<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    if let Some(blocked) = current(world, |layers| layers.planeswalker_loyalty_blocked).flatten() {
        return blocked;
    }
    let restriction = |fragment: &StaticAbilityFragment| {
        matches!(
            fragment,
            StaticAbilityFragment::PlaneswalkerLoyaltyActivationsProhibited
        )
    };
    let query =
        std::cell::LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(world));
    let blocked = world.static_sources().iter().any(|&id| {
        world.object(id).zone == Zone::Battlefield
            && world.definition(id).static_fragments().any(restriction)
            && query.continuous_fragment_available(id, restriction)
    });
    current(world, |layers| {
        layers.planeswalker_loyalty_blocked = Some(blocked)
    });
    blocked
}

/// Rule availability and exact attached players belong to one immutable world.
pub(super) fn enchanted_nonmana_nonloyalty_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
) -> bool {
    let seats = current(world, |scope| scope.enchanted_activation_prohibitions)
        .flatten()
        .unwrap_or_else(|| {
            let restriction = |fragment: &StaticAbilityFragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::EnchantedPlayerNonmanaNonloyaltyActivationsProhibited
                )
            };
            let query = std::cell::LazyCell::new(|| {
                characteristic_query::CharacteristicQuery::in_world(world)
            });
            let mut seats = 0;
            for &id in world.static_sources() {
                let provider = world.object(id);
                if provider.zone == Zone::Battlefield
                    && let Some(player) = provider.attached_to_player
                    && seats & (1 << player.index()) == 0
                    && world.definition(id).static_fragments().any(restriction)
                    && query.continuous_fragment_available(id, restriction)
                {
                    seats |= 1 << player.index();
                    if seats == 3 {
                        break;
                    }
                }
            }
            current(world, |scope| {
                scope.enchanted_activation_prohibitions = Some(seats)
            });
            seats
        });
    seats & (1 << actor.index()) != 0
}

/// One global prohibition serves every graveyard activation inspected in this world.
pub(super) fn graveyard_activations_blocked<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    if let Some(blocked) = current(world, |layers| layers.graveyard_activations_blocked).flatten() {
        return blocked;
    }
    let restriction = |fragment: &StaticAbilityFragment| {
        matches!(
            fragment,
            StaticAbilityFragment::GraveyardActivationsProhibited
        )
    };
    let query =
        std::cell::LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(world));
    let blocked = world.static_sources().iter().any(|&id| {
        world.object(id).zone == Zone::Battlefield
            && world.definition(id).static_fragments().any(restriction)
            && query.continuous_fragment_available(id, restriction)
    });
    current(world, |layers| {
        layers.graveyard_activations_blocked = Some(blocked)
    });
    blocked
}

/// The grant set belongs only to this borrowed characteristic world.
pub(super) fn legendary_grant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<bool> {
    let key = linear::identity(Some(object));
    if let Some(found) = current(world, |scope| {
        scope.legendary_grants.as_ref().map(|set| set.contains(key))
    })? {
        return Some(found);
    }
    let set = characteristic_layers::legendary_grant_recipients(world);
    let found = set.contains(key);
    current(world, |scope| scope.legendary_grants = Some(set));
    Some(found)
}

/// A direct mana menu can share the live color inventory when the source tap
/// cannot change a characteristic used by this production rule.
pub(super) fn stable_mox_amber_colors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    controller: Player,
    compute: impl FnOnce() -> u8,
) -> Option<u8> {
    if !matches!(world.layer_owner(), Some(LayerOwner::Board(_))) {
        return None;
    }
    if current(world, |scope| scope.mox_color_facts.is_none())? {
        let mut tap_animated_sources = linear::IdSet::default();
        if let Some(roles) = world.roles() {
            legality_work::charge(roles.animations.len());
            for animation in &roles.animations {
                if let Some(anchor) = animation.while_source_tapped {
                    tap_animated_sources.insert(linear::identity(Some(anchor)));
                }
            }
        }
        current(world, |scope| {
            scope.mox_color_facts = Some(MoxColorFacts {
                tap_animated_sources,
                colors: [None; 2],
            });
        });
    }
    let (cached, animates_on_tap) = current(world, |scope| {
        let facts = scope
            .mox_color_facts
            .as_ref()
            .or_rollback("Mox color facts");
        (
            facts.colors[controller.index()],
            facts
                .tap_animated_sources
                .contains(linear::identity(Some(source))),
        )
    })?;
    let object = world.object(source.card);
    if !object.tapped
        && (animates_on_tap
            || object.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::SourceTappedCreatureTypes(_)
                )
            }))
    {
        return None;
    }
    if let Some(colors) = cached {
        return Some(colors);
    }
    let colors = compute();
    current(world, |scope| {
        if let Some(facts) = &mut scope.mox_color_facts {
            facts.colors[controller.index()] = Some(colors);
        }
    });
    Some(colors)
}

type LinkedManaValues = linear::IdMap<linear::IdMap<u64>>;

/// A source has a 32-bit card ID and a 64-bit generation. Store the two
/// presence bits beside it so None and Some(0) remain distinct for each
/// of the two full-width ability identifiers in the second key.
fn linked_mana_keys(source: ObjectRef, origin: Option<u64>, cohort: Option<u64>) -> (u128, u128) {
    let object = linear::identity(Some(source)) << 2
        | u128::from(origin.is_some()) << 1
        | u128::from(cohort.is_some());
    let abilities = u128::from(origin.unwrap_or(0)) << 64 | u128::from(cohort.unwrap_or(0));
    (object, abilities)
}

/// CR 607.3. Every live card in the matching acquisition contributes once.
/// Build a single index for all sources in this immutable world. Cost
/// announcements outside a visit need only the one queried total.
pub(super) fn linked_exile_mana_value<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    origin: Option<u64>,
    cohort: Option<u64>,
) -> u64 {
    let game = world.game();
    let Some(choices) = &game.state.linked_choices else {
        return 0;
    };
    if choices.links.is_empty()
        || world.reference(source.card) != source
        || world.object(source.card).zone != Zone::Battlefield
    {
        return 0;
    }
    let key = linked_mana_keys(source, origin, cohort);
    let lookup = |totals: &LinkedManaValues| {
        totals
            .get(key.0)
            .and_then(|row| row.get(key.1))
            .copied()
            .unwrap_or(0)
    };
    let cached = current(world, |layers| {
        layers.linked_exile_mana_values.as_deref().map(lookup)
    });
    if let Some(Some(value)) = cached {
        return value;
    }
    let hidden = game.face_down_exile_identities();
    let mut totals = cached.is_some().then(Box::<LinkedManaValues>::default);
    let mut single = 0u64;
    for link in &choices.links {
        let keys = linked_mana_keys(link.source, link.ability_origin, link.acquired_link_cohort);
        let exiled = link.exiled;
        if (totals.is_none() && keys != key)
            || world.reference(exiled.card) != exiled
            || world.object(exiled.card).zone != Zone::Exile
            || !world.object(exiled.card).is_card()
            || hidden.contains(linear::identity(Some(exiled)))
        {
            continue;
        }
        let total = match &mut totals {
            Some(index) => index.entry(keys.0).entry(keys.1),
            None => &mut single,
        };
        *total = total
            .checked_add(world.definition(exiled.card).fixed_mana_value())
            .capacity("linked mana value exhausted");
    }
    let Some(totals) = totals else {
        return single;
    };
    let value = lookup(&totals);
    current(world, |layers| {
        layers.linked_exile_mana_values = Some(totals)
    });
    value
}

pub(super) fn return_linked_exile_count<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
) -> u64 {
    let rows = &world.game().state.exile_links;
    if rows.is_empty()
        || world.reference(source.card) != source
        || world.object(source.card).zone != Zone::Battlefield
    {
        return 0;
    }
    let key = linear::identity(Some(source));
    if let Some(count) = current(world, |layers| {
        layers
            .return_linked_exile_counts
            .as_ref()
            .map(|rows| rows.get(key).copied().unwrap_or(0))
    })
    .flatten()
    {
        return count;
    }
    let exiled_card = |row: &ExileLink| {
        let object = world.object(row.exiled.card);
        object.zone == Zone::Exile
            && object.is_card()
            && world.reference(row.exiled.card) == row.exiled
    };
    if current(world, |_| ()).is_none() {
        let origin = world.ability_origin(source.card);
        let count = legality_work::rows(rows)
            .iter()
            .filter(|row| row.source == source && row.ability_origin == origin && exiled_card(row))
            .count();
        return u64::try_from(count).capacity("linked exile card count");
    }

    // A large board can have many independent cohorts, each with many cards.
    // Index live counts once per borrowed world, including funding overlays.
    let mut counts = linear::IdMap::<u64>::default();
    for row in legality_work::rows(rows) {
        if world.reference(row.source.card) == row.source
            && world.object(row.source.card).zone == Zone::Battlefield
            && world.ability_origin(row.source.card) == row.ability_origin
            && exiled_card(row)
        {
            let count = counts.entry(linear::identity(Some(row.source)));
            *count = count.checked_add(1).capacity("linked exile card count");
        }
    }
    let count = counts.get(key).copied().unwrap_or(0);
    current(world, |layers| {
        layers.return_linked_exile_counts = Some(counts)
    });
    count
}

/// Index by physical card once per immutable visit. Overlays that do not
/// share a layer owner read their own rows against the same work allowance.
fn by_card<'a, W: CharacteristicWorld + ?Sized, T: 'a>(
    world: &W,
    count: usize,
    row: impl Fn(usize) -> &'a T,
    id: CardId,
    table: fn(&mut Layers) -> &mut Option<Vec<usize>>,
    key: impl Fn(&T) -> CardId,
) -> Option<&'a T> {
    if count == 0 {
        return None;
    }
    let position = current(world, |layers| {
        let index = table(layers).get_or_insert_with(|| {
            let n = world.game().state.objects.len();
            let mut index = legality_work::table(usize::MAX, n);
            legality_work::charge(count);
            for i in (0..count).rev() {
                index[key(row(i)) as usize] = i;
            }
            index
        });
        index.get(id as usize).copied().unwrap_or(usize::MAX)
    });
    match position {
        Some(i) => (i < count).then(|| row(i)),
        None => {
            legality_work::charge(count);
            (0..count).map(row).find(|r| key(r) == id)
        }
    }
}

// Mutation and snapshot code can read a single sorted row without
// constructing a table. An immutable menu can inspect every card, so
// build a dense index once and retain the incarnation check at the use.
fn ordered_card_row<'a, W: CharacteristicWorld + ?Sized, T>(
    world: &W,
    rows: &'a SharedVec<T>,
    id: CardId,
    table: fn(&mut Layers) -> &mut Option<Vec<usize>>,
    key: impl Fn(&T) -> CardId,
) -> Option<&'a T> {
    if current(world, |_| ()).is_none() {
        // A query on a separate overlay still pays to borrow the rows.
        let i = rows.binary_search_by_key(&id, key).ok()?;
        return Some(&rows[i]);
    }
    by_card(world, rows.len(), |i| &rows[i], id, table, key)
}

// Each caller supplies the owner of its exact rows. A wrapper may share
// membership without sharing the underlying world's full layer evaluation.
// The full reference keeps a replacement object in the same slot distinct.
fn exact_reference_row<'a, T: 'a>(
    owner: Option<LayerOwner>,
    scan: impl Fn() -> std::slice::Iter<'a, T>,
    at: impl Fn(usize) -> &'a T,
    object: ObjectRef,
    field: fn(&mut Layers) -> &mut Option<linear::IdIndex>,
    key: impl Fn(&T) -> ObjectRef,
    count: impl Fn(usize),
) -> Option<&'a T> {
    let lookup = |layers: &mut Layers| {
        let index = field(layers).get_or_insert_with(|| {
            let rows = scan();
            count(rows.len());
            let mut index = linear::IdIndex::default();
            for (i, row) in rows.enumerate() {
                index.insert(linear::identity(Some(key(row))), i);
            }
            index
        });
        index.get(linear::identity(Some(object)))
    };
    match owner.and_then(|owner| current_owner(owner, lookup)) {
        Some(i) => i.map(at),
        None => {
            let mut rows = scan();
            count(rows.len());
            rows.find(|row| key(row) == object)
        }
    }
}
pub(super) fn face_down_row<'a, W: CharacteristicWorld + ?Sized, T>(
    world: &W,
    rows: &'a legality_work::Rows<T>,
    object: ObjectRef,
    key: impl Fn(&T) -> ObjectRef,
) -> Option<&'a T> {
    if rows.is_empty() {
        return None;
    }
    exact_reference_row(
        world.layer_owner(),
        || rows.iter(),
        |i| &rows[i],
        object,
        |layers| &mut layers.face_down,
        key,
        legality_work::relation_reads,
    )
}
pub(super) fn masked_copy_recipe(game: &Game, object: ObjectRef) -> Option<&CopyRecipe> {
    let rows = &game.state.manifest.as_ref()?.masked_copy_recipes;
    if rows.is_empty() {
        return None;
    }
    exact_reference_row(
        game.layer_owner(),
        || rows.iter(),
        |i| &rows[i],
        object,
        |layers| &mut layers.masked_copy_recipes,
        |row| row.0,
        legality_work::relation_reads,
    )
    .map(|row| &row.1)
}
pub(super) fn meld_entry<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<meld::MeldEntry> {
    let rows = &world.roles()?.melded_permanents;
    if rows.is_empty() {
        return None;
    }
    exact_reference_row(
        world.layer_owner(),
        || rows.iter(),
        |i| &rows[i],
        object,
        |layers| &mut layers.melded_permanents,
        |row| row.object,
        legality_work::relation_reads,
    )
    .map(|row| row.entry)
}

pub(super) fn returned_aura<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<returned_auras::Row> {
    let rows = world.roles()?.returned_auras.as_ref()?;
    // A characteristic query preserves the exact role rows and their order.
    // A funding projection or proposed cast still owns a distinct index.
    exact_reference_row(
        world.characteristic_row_owner(),
        || rows.iter(),
        |i| &rows[i],
        object,
        |layers| &mut layers.returned_auras,
        |row| row.object,
        legality_work::relation_reads,
    )
    .copied()
}

pub(super) fn provider_time<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
) -> Option<u64> {
    let rows = &world.roles()?.ability_timestamps;
    if rows.is_empty() {
        return None;
    }
    // Borrowed queries and tap overlays preserve the role rows. Each
    // applicable type grant needs one exact lookup in their owner's index.
    exact_reference_row(
        world.characteristic_row_owner(),
        || rows.iter(),
        |i| &rows[i],
        source,
        |layers| &mut layers.provider_times,
        |row| row.source,
        characteristic_layers::type_reads,
    )
    .map(|row| row.timestamp)
}

pub(super) fn temporary_copy_by_reference<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<&temporary_copy::Row> {
    let rows = world.temporary_copy_rows_state().as_ref()?;
    exact_reference_row(
        world.layer_owner(),
        || rows.iter(),
        |i| &rows[i],
        object,
        |layers| &mut layers.temporary_copies,
        |r| r.object,
        legality_work::relation_reads,
    )
}

// The exact exile links belong to the base game, even when the borrower
// is projected. Resolve the donor's current zone in the caller's world.
pub(super) fn link_index<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<borrowed_activations::LinkIndex>> {
    let game = world.game();
    let rows = game.state.borrowed_links.as_deref()?;
    let index = |layers: &mut Layers| {
        Rc::clone(
            layers
                .borrowed_links
                .get_or_insert_with(|| Rc::new(borrowed_activations::LinkIndex::new(game, rows))),
        )
    };
    current(world, index).or_else(|| current(game, index))
}

pub(super) fn acquisition_history<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<linear::IdMap<graveyard_borrowing::History>> {
    let build = || Rc::new(graveyard_borrowing::History::index(world));
    current(world, |layers| {
        Rc::clone(layers.acquisitions.get_or_insert_with(build))
    })
    .unwrap_or_else(build)
}

// The printed provider fixes the graveyard scope. A donor can depend
// on the controller, so separate the two seats even for identical cards.
pub(super) fn graveyard_donors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    provider: Card,
    controller: Player,
    collect: impl FnOnce() -> Vec<CardId>,
) -> Rc<Vec<CardId>> {
    let key = (provider.index() * 2 + controller.index()) as u128;
    if let Some(Some(donors)) = current(world, |layers| layers.donors.get(key).cloned().flatten()) {
        return donors;
    }
    // Characteristic queries may read other indexes. Release the borrow
    // of the visit before collecting the matching cards.
    let donors = Rc::new(collect());
    current(world, |layers| {
        *layers.donors.entry(key) = Some(Rc::clone(&donors))
    });
    donors
}

pub(super) type Uses = linear::IdMap<linear::IdSet>;

pub(super) fn borrowed_uses<W: CharacteristicWorld + ?Sized>(world: &W) -> Rc<Uses> {
    let build = || {
        let mut uses = Uses::default();
        world.visit_active_borrowed_uses(&mut |source, slot| {
            uses.entry(linear::identity(Some(source))).insert(slot);
        });
        Rc::new(uses)
    };
    current(world, |layers| {
        Rc::clone(layers.borrowed_uses.get_or_insert_with(build))
    })
    .unwrap_or_else(build)
}

pub(super) fn source_slots<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
) -> Vec<borrowed_activations::SlotRow> {
    let Some(rows) = world.borrowed_slots_state() else {
        return Vec::new();
    };
    current(world, |layers| {
        let index = layers.source_slots.get_or_insert_with(|| {
            let mut by_source = linear::IdMap::<Vec<usize>>::default();
            for (i, row) in rows.iter().enumerate() {
                by_source.entry(linear::identity(Some(row.source))).push(i);
            }
            by_source
        });
        index
            .get(linear::identity(Some(source)))
            .into_iter()
            .flatten()
            .map(|&i| rows[i])
            .collect()
    })
    .unwrap_or_else(|| {
        rows.iter()
            .copied()
            .filter(|r| r.source == source)
            .collect()
    })
}

pub(super) fn copy_recipe_row<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<CopyRecipe> {
    let rows = world.copy_rows_state().as_ref()?;
    ordered_card_row(
        world,
        rows,
        object.card,
        |l| &mut l.recipes,
        |r| r.object.card,
    )
    .filter(|r| r.object == object)
    .map(|r| r.recipe)
}

pub(super) fn named_counter_row<'a, W: CharacteristicWorld + ?Sized>(
    world: &W,
    rows: &'a live_counters::Rows,
    object: ObjectRef,
) -> Option<&'a live_counters::NamedCounterRow> {
    ordered_card_row(
        world,
        rows.as_ref()?,
        object.card,
        |l| &mut l.named_counters,
        |r| r.object().card,
    )
    .filter(|r| r.object() == object)
}

pub(super) fn ordinary_graveyard_play(
    game: &Game,
    object: ObjectRef,
) -> Option<&PaidGraveyardCastPermission> {
    ordered_card_row(
        game,
        game.state
            .linked_choices
            .as_ref()?
            .ordinary_graveyard_plays
            .as_ref()?,
        object.card,
        |layers| &mut layers.ordinary_graveyard_plays,
        PaidGraveyardCastPermission::exact_card_id,
    )
    .filter(|row| row.exact_card == Some(object))
}

pub(super) fn attacker(game: &Game, id: CardId) -> Option<&Attacker> {
    by_card(
        game,
        game.state.attackers.len(),
        |i| &game.state.attackers[i],
        id,
        |l| &mut l.attackers,
        |a| a.card,
    )
}

/// Share actual combat rows across one standalone query. Size the index by
/// attackers, since most objects may be idle. A visit already has its own index.
pub(super) fn query_attacker<'a>(
    game: &'a Game,
    id: CardId,
    attackers: &std::cell::OnceCell<linear::IdIndex>,
) -> Option<&'a Attacker> {
    let rows = &game.state.attackers;
    if rows.len() <= 1 || current(game, |_| ()).is_some() {
        return attacker(game, id);
    }
    let index = attackers.get_or_init(|| {
        let mut index = linear::IdIndex::default();
        for (i, attacker) in rows.iter().enumerate() {
            index.insert(u128::from(attacker.card), i);
        }
        index
    });
    index.get(u128::from(id)).map(|i| &rows[i])
}

pub(super) fn blocking(game: &Game, id: CardId) -> bool {
    by_card(
        game,
        game.state.blocking.len(),
        |i| &game.state.blocking[i],
        id,
        |l| &mut l.blockers,
        |&id| id,
    )
    .is_some()
}
pub(super) fn blocking_source(game: &Game, blocker: CardId, attacker: CardId) -> bool {
    let key = |b: CardId, a: CardId| (u128::from(b) << 64) | u128::from(a);
    current(game, |layers| {
        layers
            .block_pairs
            .get_or_insert_with(|| {
                let mut pairs = linear::IdSet::default();
                for &(b, a) in &game.state.blocks {
                    pairs.insert(key(b, a));
                }
                pairs
            })
            .contains(key(blocker, attacker))
    })
    .unwrap_or_else(|| game.state.blocks.contains(&(blocker, attacker)))
}

/// Group committed blocks by the exact attacker. A selected declaration is
/// separate and contributes no damage assignment or blocking statistic.
pub(super) fn declared_blockers(
    game: &Game,
    attacker: ObjectRef,
) -> impl Iterator<Item = ObjectRef> + '_ {
    let index = current(game, |layers| layers.blockers_by_attacker.clone())
        .flatten()
        .unwrap_or_else(|| {
            let mut index = linear::IdMap::<Vec<ObjectRef>>::default();
            for &(blocker, attacker) in legality_work::rows(&game.state.blocks) {
                index
                    .entry(linear::identity(Some(game.object_ref(attacker))))
                    .push(game.object_ref(blocker));
            }
            let index = Rc::new(index);
            current(game, |layers| {
                layers.blockers_by_attacker = Some(Rc::clone(&index))
            });
            index
        });
    let key = linear::identity(Some(attacker));
    let mut next = 0;
    std::iter::from_fn(move || {
        let blocker = *index.get(key)?.get(next)?;
        next += 1;
        legality_work::charge(1);
        Some(blocker)
    })
}

/// Unlike a current battlefield choice, the history can contain multiple
/// incarnations of one card. Share an exact-object index for this visit only.
pub(super) fn entry_controller(game: &Game, object: ObjectRef) -> Option<Player> {
    let history = game.state.entered_this_turn.as_ref()?;
    exact_reference_row(
        game.layer_owner(),
        || history.iter(),
        |i| &history[i],
        object,
        |layers| &mut layers.turn_entries,
        |entry| entry.object,
        legality_work::entry_history_rows,
    )
    .map(|entry| entry.controller)
}

pub(super) fn entry<W: CharacteristicWorld + ?Sized>(
    world: &W,
    object: ObjectRef,
) -> Option<entry_choices::ChoiceRow> {
    let entries = world.entry_rows().as_ref()?;
    by_card(
        world,
        entries.len(),
        |i| &entries[i],
        object.card,
        |l| &mut l.entries,
        |r| {
            #[cfg(feature = "test-support")]
            ability_world::TEST_ENTRY_READS.set(ability_world::TEST_ENTRY_READS.get() + 1);
            r.object.card
        },
    )
    .copied()
    .filter(|r| r.object == object)
}

fn exact_member<'a>(
    game: &Game,
    read: impl Fn() -> &'a [ObjectRef],
    object: ObjectRef,
    table: fn(&mut Layers) -> &mut Option<linear::IdSet>,
    fallback: impl FnOnce(&[ObjectRef]) -> bool,
) -> bool {
    // A SharedVec coerced to a slice before this call would reserve a
    // complete scan per lookup, even when we hit the menu's index.
    current(game, |layers| {
        table(layers)
            .get_or_insert_with(|| linear::IdSet::objects(read()))
            .contains(linear::identity(Some(object)))
    })
    .unwrap_or_else(|| fallback(legality_work::rows(read())))
}

/// Permissions stay sorted by card ID at insertion. Keep each card's complete
/// range in order for one immutable visit. Each route still checks the exact
/// incarnation, player, duration and the selected spell face independently.
pub(super) fn exile_permissions_for(game: &Game, card: CardId) -> &[ExilePlayPermission] {
    let rows = &game.state.exile_permissions;
    if rows.is_empty() {
        return &[];
    }
    let range = current(game, |layers| {
        let ranges = layers.exile_permission_ranges.get_or_insert_with(|| {
            let mut ranges = legality_work::table(0..0, game.state.objects.len());
            for (slot, grant) in rows.iter().enumerate() {
                let range = &mut ranges[grant.object.card as usize];
                if range.end == 0 {
                    range.start = slot;
                }
                range.end = slot + 1;
            }
            ranges
        });
        ranges[card as usize].clone()
    })
    .unwrap_or_else(|| {
        // One-off reads outside the shared query need no board-sized table.
        let first = rows.partition_point(|row| row.object.card < card);
        let end = rows.partition_point(|row| row.object.card <= card);
        first..end
    });
    &rows[range]
}

pub(super) fn exile_index(game: &Game) -> Option<Rc<linked_choices::ExileIndex>> {
    let choices = game.state.linked_choices.as_ref()?;
    current(game, |layers| {
        Rc::clone(
            layers
                .exile
                .get_or_insert_with(|| Rc::new(choices.index_exiles(game))),
        )
    })
}

pub(super) fn plotted(game: &Game, id: CardId) -> Option<&plot::PlottedCard> {
    let rows = &game.state.plot.as_ref()?.cards;
    by_card(
        game,
        rows.len(),
        |i| &rows[i],
        id,
        |layers| &mut layers.plotted,
        |row| row.object.card,
    )
}

pub(super) fn foretold(game: &Game, object: ObjectRef) -> Option<&plot::ForetoldCard> {
    let rows = &game.state.plot.as_ref()?.foretold;
    by_card(
        game,
        rows.len(),
        |i| &rows[i],
        object.card,
        |layers| &mut layers.foretold,
        |row| row.object.card,
    )
    .filter(|row| row.object == object)
}

/// A target clause can ask about every permanent. Cache contributors for
/// the exact source, including its generation. A different source debits
/// the full replacement scan, even if a later clause returns to this one.
pub(super) fn paid_contributor(
    game: &Game,
    source: ObjectRef,
    object: ObjectRef,
    saddle: bool,
) -> bool {
    let read = || {
        let rows = if saddle {
            game.saddle_contributors(source)
        } else {
            game.crew_contributors(source)
        };
        legality_work::relation_reads(rows.len());
        legality_work::rows(rows)
    };
    current(game, |layers| {
        let slot = if saddle {
            &mut layers.saddle_contributors
        } else {
            &mut layers.crew_contributors
        };
        if slot.as_ref().is_some_and(|(cached, _)| *cached != source) {
            *slot = None;
        }
        slot.get_or_insert_with(|| (source, linear::IdSet::objects(read())))
            .1
            .contains(linear::identity(Some(object)))
    })
    .unwrap_or_else(|| read().contains(&object))
}

// A single live offer can price every card in a resolution menu.
// Keep its public exact-object list in order and index the serials
// only for this visit, never across a cast, a move or a restore.
pub(super) fn resolution_offers(game: &Game, object: ObjectRef) -> bool {
    game.state
        .resolution_free_casts
        .as_ref()
        .is_some_and(|offer| {
            exact_member(
                game,
                || {
                    legality_work::relation_reads(offer.remaining.len());
                    &offer.remaining
                },
                object,
                |l| &mut l.resolution_offers,
                |rows| rows.contains(&object),
            )
        })
}

pub(super) fn crewed(game: &Game, object: ObjectRef) -> bool {
    game.state.crew.as_ref().is_some_and(|crew| {
        exact_member(
            game,
            || &crew.animated,
            object,
            |l| &mut l.crewed,
            |rows| rows.binary_search(&object).is_ok(),
        )
    })
}
pub(super) fn entered_graveyard(game: &Game, object: ObjectRef) -> bool {
    game.state.graveyard_entries.as_ref().is_some_and(|rows| {
        exact_member(
            game,
            || rows,
            object,
            |l| &mut l.graveyard_entries,
            |rows| {
                rows.binary_search_by_key(&object.card, |r| r.card)
                    .is_ok_and(|i| rows[i] == object)
            },
        )
    })
}
pub(super) fn entered_graveyard_from_battlefield(game: &Game, object: ObjectRef) -> bool {
    game.state
        .battlefield_graveyard_entries
        .as_ref()
        .is_some_and(|rows| {
            exact_member(
                game,
                || rows,
                object,
                |l| &mut l.battlefield_graveyard_entries,
                |rows| {
                    rows.binary_search_by_key(&object.card, |r| r.card)
                        .is_ok_and(|i| rows[i] == object)
                },
            )
        })
}
pub(super) fn ignores_defender(game: &Game, id: CardId) -> bool {
    game.state.combat_rules.as_ref().is_some_and(|rules| {
        let object = game.object_ref(id);
        exact_member(
            game,
            || &rules.attack_without_defender,
            object,
            |l| &mut l.ignores_defender,
            |rows| rows.contains(&object),
        )
    })
}
pub(super) fn cannot_block(game: &Game, id: CardId) -> bool {
    game.state.combat_rules.as_ref().is_some_and(|rules| {
        let object = game.object_ref(id);
        exact_member(
            game,
            || &rules.cannot_block_this_combat,
            object,
            |l| &mut l.cannot_block,
            |rows| rows.contains(&object),
        )
    })
}
pub(super) fn attacked(game: &Game, object: ObjectRef) -> bool {
    exact_member(
        game,
        || &game.state.attacked_this_turn,
        object,
        |l| &mut l.attacked,
        |rows| rows.contains(&object),
    )
}

/// Actual damage follows the dealer's incarnation across changes of control.
/// Mana damage belongs to the projected world and must not escape its visit.
pub(super) fn player_damage_recipients<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<linear::IdMap<u8>> {
    let owner = world.characteristic_row_owner();
    if let Some(index) = owner
        .and_then(|owner| current_owner(owner, |layers| layers.player_damage_recipients.clone()))
        .flatten()
    {
        return index;
    }
    let rows = world.player_damage_history();
    legality_work::relation_reads(rows.len());
    let mut index = linear::IdMap::<u8>::default();
    for row in legality_work::rows(rows) {
        if row.amount > 0 {
            *index.entry(linear::identity(Some(row.source))) |= 1 << row.recipient.index();
        }
    }
    let index = Rc::new(index);
    if let Some(owner) = owner {
        current_owner(owner, |layers| {
            layers.player_damage_recipients = Some(index.clone())
        });
    }
    index
}
pub(super) fn activated(
    game: &Game,
    object: ObjectRef,
    history: &legality_work::Rows<ObjectRef>,
) -> bool {
    exact_member(
        game,
        || history,
        object,
        |l| &mut l.activated,
        |rows| rows.binary_search(&object).is_ok(),
    )
}
pub(super) fn blocked(
    game: &Game,
    object: ObjectRef,
    history: &legality_work::Rows<ObjectRef>,
) -> bool {
    exact_member(
        game,
        || history,
        object,
        |l| &mut l.blocked,
        |rows| rows.binary_search(&object).is_ok(),
    )
}

pub(super) fn blocked_this_combat(
    game: &Game,
    object: ObjectRef,
    history: &legality_work::Rows<ObjectRef>,
) -> bool {
    exact_member(
        game,
        || history,
        object,
        |layers| &mut layers.blocked_this_combat,
        |rows| rows.binary_search(&object).is_ok(),
    )
}

pub(super) fn zombie_block_opponent(
    game: &Game,
    object: ObjectRef,
    history: &legality_work::Rows<ObjectRef>,
) -> bool {
    exact_member(
        game,
        || history,
        object,
        |layers| &mut layers.zombie_block_opponents,
        |rows| rows.binary_search(&object).is_ok(),
    )
}

pub(super) fn controls_subtype(game: &Game, actor: Player, types: &'static [&'static str]) -> bool {
    controls_subtype_in_text(game, actor, types, TextChanges::default())
}

/// Two lands with the same printed ability can refer to different basic land types.
/// Cache both positive and negative answers only within this menu.
pub(super) fn controls_subtype_in_text(
    game: &Game,
    actor: Player,
    types: &'static [&'static str],
    words: TextChanges,
) -> bool {
    if let Some(found) = current(game, |view| {
        view.controlled_subtypes.iter().find_map(|row| {
            (actor == row.actor && types == row.types && words == row.words).then_some(row.found)
        })
    })
    .flatten()
    {
        return found;
    }
    #[cfg(feature = "test-support")]
    SUBTYPE_SCANS.set(SUBTYPE_SCANS.get() + 1);
    let found = game.state.objects.iter().enumerate().any(|(id, o)| {
        if o.zone != Zone::Battlefield || o.controller != actor {
            return false;
        }
        let values = game.granted_subtypes(id as CardId);
        types.iter().any(|s| values.has(o.card, words.subtype(s)))
    });
    current(game, |view| {
        if view.controlled_subtypes.len() < 64 {
            view.controlled_subtypes.push(ControlledSubtypes {
                actor,
                types,
                words,
                found,
            });
        }
    });
    found
}

fn shared_layers<W: CharacteristicWorld + ?Sized>(
    world: &W,
    inherited: bool,
) -> Rc<AbilityEvaluation> {
    fn slot(view: &mut Layers, inherited: bool) -> &mut Option<Rc<AbilityEvaluation>> {
        if inherited {
            &mut view.inherited
        } else {
            &mut view.ordinary
        }
    }
    if let Some(set) = current(world, |view| slot(view, inherited).clone()).flatten() {
        return set;
    }
    // Standalone layer queries also need a single index of combat rows.
    // Projections share the underlying combat list but evaluate their own objects.
    let set = during_visit(world.game(), || {
        during_visit(world, || Rc::new(evaluate(world, inherited)))
    });
    current(world, |view| *slot(view, inherited) = Some(Rc::clone(&set)));
    set
}

/// One live qualifier for actual, full-layer, and projected funding queries.
pub(super) fn controlled_subtype_keywords<W: CharacteristicWorld + ?Sized>(
    world: &W,
    fragment: StaticAbilityFragment,
    source: ObjectRef,
    id: CardId,
) -> Option<Keywords> {
    match fragment {
        StaticAbilityFragment::ControlledAttackersWithoutSubtype {
            subtype, keywords, ..
        } => world
            .controlled_attacker_without_subtype(source, id, subtype)
            .then_some(keywords),
        StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes,
            creature_only,
            legendary,
            other,
            keywords,
        } => (world.object(id).controller == world.object(source.card).controller
            && (!other || world.reference(id) != source)
            && (!creature_only || world.kinds(id) & 1 != 0)
            && (!legendary || world.legendary(id))
            && {
                let added = world.subtypes(id);
                let card = world.definition(id);
                subtypes.iter().any(|&typ| added.has(card, typ))
            })
        .then_some(keywords),
        StaticAbilityFragment::ControlledEquippedSubtypeKeywords { subtype, keywords } => {
            (world.object(id).controller == world.object(source.card).controller
                && world.kinds(id) & 1 != 0
                && world.subtypes(id).has(world.definition(id), subtype)
                && world.equipped(id))
            .then_some(keywords)
        }
        _ => None,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct EvaluatedAbilityGroup {
    pub source: ObjectRef,
    pub group: usize,
    pub first_layer: AbilityLayer,
    pub effect: Option<usize>,
    pub enabled: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct AbilityEvaluation {
    pub result: LayerSixResult,
    pub lands_lose_nonmana_abilities: bool,
    pub groups: legality_work::Rows<EvaluatedAbilityGroup>,
    // Groups are appended in printed order, contiguous for a given source.
    first_group: legality_work::Rows<usize>,
    /// Layer-seven portions of static abilities acquired by Equipment.
    equipped_bonuses: legality_work::Rows<Stats>,
    active_self_grants: linear::IdSet,
    nonmana_self_activations: OnceCell<linear::IdSet>,
    shared_borrowed: OnceCell<linear::IdMap<borrowed_activations::SharedBorrowedCapabilities>>,
}

// One empty pair per thread. An evaluation owns its buffers until the last
// Rc goes away, so nested cast, payment and board worlds cannot alias. An
// exceptionally large game still works but does not set a permanent floor
// on the memory retained by a search worker.
#[derive(Default)]
struct LayerBuffers {
    objects: Vec<LayerSixObject>,
    first_group: Vec<usize>,
}

thread_local! {
    static SPARE_LAYERS: std::cell::Cell<LayerBuffers> = const {
        std::cell::Cell::new(LayerBuffers { objects: Vec::new(), first_group: Vec::new() })
    };
}

impl Drop for AbilityEvaluation {
    fn drop(&mut self) {
        let objects = self.result.objects.take_empty_buffer();
        let first_group = self.first_group.take_empty_buffer();
        if objects.capacity().max(first_group.capacity()) <= 4096 {
            let _ = SPARE_LAYERS.try_with(|spare| {
                spare.set(LayerBuffers {
                    objects,
                    first_group,
                })
            });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AbilityEvaluation {
    // Each evaluation covers one incarnation of each object. Callers
    // validate the supplied ObjectRef against that world before lookup.
    fn acquisition_key(recipient: CardId, time: u64) -> u128 {
        (u128::from(recipient) << 64) | u128::from(time)
    }
    pub(super) fn has_self_grant(&self, recipient: CardId, time: u64) -> bool {
        self.active_self_grants
            .contains(Self::acquisition_key(recipient, time))
    }

    pub(super) fn has_nonmana_self_activation<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        recipient: CardId,
    ) -> bool {
        self.nonmana_self_activations
            .get_or_init(|| {
                let mut sources = linear::IdSet::default();
                if let Some(grants) = &world.game().state.self_granted_abilities {
                    for row in grants.iter() {
                        let id = row.recipient.card;
                        if world.reference(id) == row.recipient
                            && self.has_self_grant(id, row.timestamp)
                            && row
                                .expires_turn
                                .is_none_or(|turn| turn == world.game().state.turn)
                            && row.kind.activation().is_some_and(|ability| {
                                row.granting_card
                                    .activation(ability)
                                    .mana_production()
                                    .is_none()
                            })
                        {
                            sources.insert(u128::from(id));
                        }
                    }
                }
                sources
            })
            .contains(u128::from(recipient))
    }

    pub(super) fn shared_borrowed_capabilities<'a, W: CharacteristicWorld + ?Sized>(
        &'a self,
        world: &'a W,
        recipient: CardId,
        mana: bool,
    ) -> impl Iterator<Item = &'a borrowed_activations::SharedBorrowedCapabilities> + 'a {
        let shared = &self.shared_borrowed;
        self.result.objects[recipient as usize]
            .grants
            .iter()
            .filter_map(move |grant| {
                if grant.kind != GrantedAbilityKind::LinkedExileActivations
                    && !(mana && grant.kind == GrantedAbilityKind::LinkedExileManaActivations)
                {
                    return None;
                }
                shared
                    .get_or_init(|| borrowed_activations::shared_capabilities(world))
                    .get(linear::identity(Some(grant.source)))
            })
    }

    pub fn equipped_creature_bonus(&self, recipient: CardId) -> Stats {
        self.equipped_bonuses
            .get(recipient as usize)
            .copied()
            .unwrap_or_default()
    }

    pub fn group_available(&self, source: ObjectRef, group: usize) -> bool {
        let Some(row) = self
            .first_group
            .get(source.card as usize)
            .and_then(|first| first.checked_add(group))
            .and_then(|index| self.groups.get(index))
            .filter(|r| r.source == source && r.group == group)
        else {
            return false;
        };
        row.enabled
            && (row.first_layer < AbilityLayer::Ability
                || row.effect.is_some_and(|i| self.result.started[i])
                || (row.effect.is_none() && self.result.objects[source.card as usize].printed))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn timestamp<W: CharacteristicWorld + ?Sized>(world: &W, source: ObjectRef) -> u64 {
    provider_time(world, source)
        .or_rollback("layer6 static provider has a shared entry/attachment timestamp")
}

fn acquired_static_effect<W: CharacteristicWorld + ?Sized>(
    world: &W,
    grant: &LayerSixGrant,
    fragment: StaticAbilityFragment,
) -> Option<(CardId, LayerSixEffect, Option<Stats>)> {
    let source = world.reference(grant.recipient);
    let (recipient, keywords, stats) = match fragment {
        StaticAbilityFragment::EnchantedEquipmentGrantsBonus(bonus) => {
            let bearer = world.object(source.card).attached_to?;
            if !world.attached(source, bearer.card) || world.kinds(bearer.card) & 1 == 0 {
                return None;
            }
            (bearer.card, bonus.keywords, Some(bonus.stats))
        }
        StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(keywords)
            if !world.object(source.card).tapped =>
        {
            (source.card, keywords, None)
        }
        _ => return None,
    };
    let acquisition = grant.abilities[0];
    // CR 613.7a: the granted static ability uses the later of its source's
    // current timestamp and the timestamp of the granting effect.
    let source_time = provider_time(world, source).or_else(|| {
        world
            .temporary_copy_rows_state()
            .as_ref()?
            .iter()
            .find(|row| row.object == source)?
            .layers
            .last()
            .map(|layer| layer.value.provider_timestamp)
    });
    Some((
        recipient,
        LayerSixEffect {
            provider: None,
            started_earlier: false,
            timestamp: source_time.unwrap_or(0).max(acquisition.timestamp),
            recipients: vec![recipient],
            action: LayerSixAction::AcquiredStaticKeywords {
                source: source.card,
                acquisition,
                keywords,
            },
        },
        stats,
    ))
}

/// The same classification drives timestamp registration and the actual
/// layer-six pass. An attachment can only grant to its current bearer.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LayerSixRecipients {
    ControlledCreatureSubtype(&'static str),
    ControlledCreatures,
    OpposingCreatures,
    Source,
    Attached,
    General,
}

pub(super) fn grant_recipients(fragment: &StaticAbilityFragment) -> Option<LayerSixRecipients> {
    use StaticAbilityFragment::*;
    Some(match fragment {
        ControlledCreatureTrigger { .. } => LayerSixRecipients::ControlledCreatures,
        OpposingCreatureTargetTrigger { .. } => LayerSixRecipients::OpposingCreatures,
        ControlledCreatureSubtypeEntryTrigger { subtype, .. }
        | ControlledCreatureSubtypeAttackTrigger { subtype, .. }
        | TapMana {
            recipients:
                crate::cards::ManaRecipients::ControlledKindAndSubtype {
                    kinds: crate::cards::CREATURE_KIND,
                    subtype,
                },
            ..
        } => LayerSixRecipients::ControlledCreatureSubtype(subtype),
        KeywordGrant(grant) if grant.source_only() => LayerSixRecipients::Source,
        SourcePlusOnePlacedKeywords(..)
        | SourceCounterSubtype { .. }
        | SourceCounterCreature { .. }
        | SourceAdditionalCreature { .. }
        | SourceCelebrationCreatureForm { .. }
        | SourceMaxSpeedActivation(..)
        | SourceConditionalActivation { .. }
        | SourceEntryModeActivation { .. }
        | HarnessedTrigger(..)
        | SourceConditionalAttackTrigger { .. }
        | SourceConditionalDeathTrigger { .. }
        | SourceConditionalWard { .. }
        | LinkedExileKeywords(_)
        | TapMana {
            recipients: crate::cards::ManaRecipients::Source,
            ..
        } => LayerSixRecipients::Source,
        AttachmentKeywords(..)
        | AttachedIntimidate
        | AttachmentConditionalBonus { .. }
        | EnchantedEquipmentGrantsBonus(_)
        | EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
        | AttachmentEntryTurnKeywords(..)
        | AttachmentAttackingKeywords(..)
        | AdditionalTriggers {
            scope: crate::cards::AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath,
            ..
        }
        | AttachedLinkedExileKeywords(_)
        | AttachmentTrigger(..)
        | AttachmentConditionalTrigger { .. }
        | AttachmentLookAtLibraryTop
        | AttachmentActivation { .. }
        | AttachmentConditionalActivation { .. }
        | AttachmentManaActivation(_)
        | AttachmentMana { .. }
        | AttachmentToxic(_)
        | AttachmentProtectionFromSubtype(_)
        | AttachmentColorProtectionPreservingAuras => LayerSixRecipients::Attached,
        PlusOnePlacedKeywords { .. }
        | ConditionalWard { .. }
        | CounterBearingPermanentWard { .. }
        | ControlledPermanentWard { .. }
        | OwnTurnSourceAndKindCreatureWard { .. }
        | ControlledTransformedKeywordsAndWard { .. }
        | OwnedCommanderCreatureTrigger { .. }
        | ControlledArtifactCreatureTrigger { .. }
        | OtherEnchantmentStepTrigger(_)
        | OtherControlledColoredCreatureTapTrigger { .. }
        | ControlledSubtypeCastTrigger { .. }
        | GrantLinkedExileCreatureActivationsWithCounter(_)
        | TapMana { .. }
        | OtherControlledSubtypeTapManaActivation { .. }
        | CounterKeywords(..)
        | DeathBaronLord
        | KeywordGrant(..)
        | ChosenTypeKeywords(..)
        | ChosenTypeKeywordsWithCitysBlessing(..)
        | EntryChosenPermanentKeywords(_)
        | ProtectionFromChosenManaValueParity
        | ControlledEquippedCreatureKeywords(_)
        | ConditionalEquippedCreatureKeywords { .. }
        | ControlledTappedKeywords { .. }
        | ControlledUntappedCreatureKeywords { .. }
        | ControlledOtherTappedLegendaryCreatureKeywords { .. }
        | OtherControlledLegendaryCreatureKeywords(_)
        | ControlledMulticoloredCreatureKeywords(_)
        | OpponentPlayerAttackerKeywords(..)
        | EnchantedPlayerAttackerKeywords(..)
        | ChosenPlaneswalkerHexproof
        | ControlledPlaneswalkerActivation(..)
        | ControlledArtifactFood(_)
        | OtherCreaturesFood(_)
        | ControlledArtifactActivation(_)
        | ControlledLandActivation(_)
        | GraveyardArtifactActivation(_)
        | GraveyardCreatureScavenge(_)
        | HandCreatureActivation(_)
        | ControlledCreatureActivation(_)
        | ControlledCreatureKeywordActivation { .. }
        | ControlledCreatureKeywordGrant { .. }
        | OtherControlledCreatureKeywordGrant { .. }
        | ControlledSubtypeActivation { .. }
        | SubtypeActivation { .. }
        | ControlledNontokenCreatureActivation(_)
        | ControlledFaceDownCreatureActivation(_)
        | ControlledPermanentTargetTax { .. }
        | ControlledPlaneswalkerAttackLimit
        | ControlledSubtypeUnionKeywords { .. }
        | ControlledAttackersWithoutSubtype { .. }
        | ControlledEquippedSubtypeKeywords { .. }
        | OtherControlledSubtypeToxic { .. }
        | OtherControlledSubtypeProtection { .. }
        | ControlledToxicCreatureKeywords { .. }
        | GrantRiotToOtherControlledSubtype(_)
        | ControlledUntappedSubtypeKeywords { .. }
        | LiveKeywords(..) => LayerSixRecipients::General,
        _ => return None,
    })
}

fn attachment_recipient(attached_to: Option<ObjectRef>) -> std::ops::Range<usize> {
    match attached_to {
        Some(object) => {
            let id = object.card as usize;
            id..id + 1
        }
        None => 0..0,
    }
}

// A condition reads the provider in this world, independent of the recipient.
// Keep the result local to this pass, including for a projected payment.
fn grant_enabled<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    fragment: &StaticAbilityFragment,
) -> bool {
    match *fragment {
        StaticAbilityFragment::KeywordGrant(grant)
        | StaticAbilityFragment::StaticRuleGrant(grant) => {
            if grant.source_only() && grant.condition.is_some() {
                legality_work::source_conditional_keyword_row();
            }
            grant
                .condition
                .is_none_or(|value| world.value(value, source.card) != 0)
        }
        _ => true,
    }
}

/// Shared by layer six, direct rules and speculative payment worlds.
pub(super) fn counter_keywords<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    id: CardId,
    grant: crate::cards::CounterGrant,
) -> Option<Keywords> {
    let controller = world.object(source.card).controller;
    (world.object(id).controller == controller
        && (!grant.other || world.reference(id) != source)
        && (!grant.own_turn || world.game().state.active == controller)
        && world.kinds(id) & 1 != 0
        && grant.kind.map_or_else(
            || world.counter_amounts(id).has_any(),
            |kind| world.counter_count(id, kind) > 0,
        ))
    .then_some(grant.keywords)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn grant_fragment<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    fragment: &StaticAbilityFragment,
    (id, recipients): (CardId, LayerSixRecipients),
    subtypes: impl FnOnce() -> GrantedSubtypes,
    time: u64,
    mana_origin: ManaGrantOrigin,
) -> Option<LayerSixGrant> {
    let provider = world.object(source.card);
    let target = world.object(id);
    let required_zone = match fragment {
        StaticAbilityFragment::HandCreatureActivation(_) => Zone::Hand,
        StaticAbilityFragment::GraveyardArtifactActivation(_)
        | StaticAbilityFragment::GraveyardCreatureScavenge(_) => Zone::Graveyard,
        _ => Zone::Battlefield,
    };
    if target.zone != required_zone {
        return None;
    }
    let own = provider.controller == target.controller;
    let key = |kind| GrantedAbilityKey {
        source,
        kind,
        granting_card: provider.card,
        grantor_controller: provider.controller,
        timestamp: time,
        fragment: match mana_origin {
            ManaGrantOrigin::Static { line, fragment, .. } => Some((line, fragment)),
            _ => None,
        },
    };
    let activated = |index| key(GrantedAbilityKind::ActivatedTemplate(index));
    let triggered = |index| key(GrantedAbilityKind::TriggeredTemplate(index));
    if matches!(
        fragment,
        StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_)
            | StaticAbilityFragment::AttachedIntimidate
            | StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
    ) {
        if !world.attached(source, id) {
            return None;
        }
        let ability = match *fragment {
            StaticAbilityFragment::AttachedIntimidate => GrantedAbilityKind::Intimidate,
            StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_) if world.is_equipment(id) => {
                GrantedAbilityKind::EquippedCreatureBonus
            }
            StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(keywords)
                if world.is_equipment(source.card) && world.kinds(id) & 1 != 0 =>
            {
                GrantedAbilityKind::UntappedSelfKeywords(keywords)
            }
            _ => return None,
        };
        return Some(LayerSixGrant {
            recipient: id,
            toxic: 0,
            condition: GrantCondition::Always,
            keywords: Keywords::NONE,
            abilities: vec![key(ability)],
            mana: Vec::new(),
        });
    }
    if let StaticAbilityFragment::ControlledCreatureKeywordActivation { keyword, .. }
    | StaticAbilityFragment::ControlledCreatureKeywordGrant { keyword, .. }
    | StaticAbilityFragment::OtherControlledCreatureKeywordGrant { keyword, .. } = *fragment
    {
        if !own || world.kinds(id) & 1 == 0 {
            return None;
        }
        let (keywords, abilities) = match *fragment {
            StaticAbilityFragment::ControlledCreatureKeywordActivation { ability, .. } => {
                (Keywords::NONE, vec![activated(ability)])
            }
            StaticAbilityFragment::OtherControlledCreatureKeywordGrant { .. }
                if id == source.card =>
            {
                return None;
            }
            StaticAbilityFragment::ControlledCreatureKeywordGrant { grant, .. }
            | StaticAbilityFragment::OtherControlledCreatureKeywordGrant { grant, .. } => {
                (grant, Vec::new())
            }
            _ => unreachable!(),
        };
        return Some(LayerSixGrant {
            recipient: id,
            toxic: 0,
            condition: GrantCondition::Keyword(keyword),
            keywords,
            abilities,
            mana: Vec::new(),
        });
    }
    let toxic = match *fragment {
        StaticAbilityFragment::OtherControlledSubtypeToxic { subtype, amount }
            if own
                && id != source.card
                && world.subtypes(id).has(world.definition(id), subtype) =>
        {
            amount
        }
        StaticAbilityFragment::AttachmentToxic(amount)
            if world.attached(source, id) && world.kinds(id) & 1 != 0 =>
        {
            amount
        }
        _ => 0,
    };
    if toxic != 0 {
        return Some(LayerSixGrant {
            recipient: id,
            toxic,
            condition: GrantCondition::Always,
            keywords: Keywords::NONE,
            abilities: Vec::new(),
            mana: Vec::new(),
        });
    }
    if let StaticAbilityFragment::ControlledToxicCreatureKeywords {
        condition,
        keywords,
    } = *fragment
    {
        return (own && world.kinds(id) & 1 != 0 && world.value(condition, source.card) != 0)
            .then_some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Toxic,
                keywords,
                abilities: Vec::new(),
                mana: Vec::new(),
            });
    }
    let protected_from = match *fragment {
        StaticAbilityFragment::AttachmentProtectionFromSubtype(subtype)
            if world.attached(source, id) =>
        {
            Some(ability_order::SourceProtection::Any(subtype))
        }
        StaticAbilityFragment::AttachmentColorProtectionPreservingAuras
            if world.attached(source, id) =>
        {
            Some(ability_order::SourceProtection::EachColorPreservingAuras)
        }
        StaticAbilityFragment::OtherControlledSubtypeProtection { subtype, from }
            if own
                && world.reference(id) != source
                && world.subtypes(id).has(world.definition(id), subtype) =>
        {
            Some(ability_order::SourceProtection::Any(from))
        }
        _ => None,
    };
    if let Some(rule) = protected_from {
        return Some(LayerSixGrant {
            recipient: id,
            toxic: 0,
            condition: GrantCondition::Always,
            keywords: Keywords::NONE,
            abilities: vec![key(GrantedAbilityKind::ProtectionFrom(rule))],
            mana: Vec::new(),
        });
    }
    let keywords = match *fragment {
        StaticAbilityFragment::LinkedExileKeywords(allowed)
        | StaticAbilityFragment::AttachedLinkedExileKeywords(allowed) => {
            let applies = match fragment {
                StaticAbilityFragment::AttachedLinkedExileKeywords(_) => world.attached(source, id),
                _ => source.card == id,
            };
            if !applies {
                return None;
            }
            let (keywords, protection) = world.game().linked_exile_keywords(world, source, allowed);
            return (keywords != Keywords::NONE || !protection.is_empty()).then(|| LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords,
                abilities: protection
                    .into_iter()
                    .map(|subtype| key(GrantedAbilityKind::ProtectionFrom(subtype)))
                    .collect(),
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::AttachmentKeywords(value)
        | StaticAbilityFragment::AttachmentRule(value) => {
            if !world.attached(source, id) {
                return None;
            }
            provider.text_changes.keywords(value)
        }
        StaticAbilityFragment::AttachmentConditionalBonus { condition, bonus } => {
            if !world.attached(source, id) || world.value(condition, source.card) == 0 {
                return None;
            }
            provider.text_changes.keywords(bonus.keywords)
        }
        StaticAbilityFragment::AttachmentAttackingKeywords(value) => {
            if provider.attached_to.is_none_or(|target| target.card != id)
                || !world.attacking(id)
                || !world.attached(source, id)
            {
                return None;
            }
            value
        }
        StaticAbilityFragment::AttachmentEntryTurnKeywords(value) => {
            if !world.attached(source, id) || !world.entered_this_turn(source) {
                return None;
            }
            value
        }
        StaticAbilityFragment::AttachmentMana { .. } | StaticAbilityFragment::TapMana { .. } => {
            let (production, sacrifice) = match *fragment {
                StaticAbilityFragment::AttachmentMana {
                    kinds,
                    production,
                    sacrifice,
                } => {
                    if !world.attachment_link(source, world.reference(id))
                        || kinds != 0 && world.kinds(id) & kinds == 0
                        || world.kinds(source.card) & 1 != 0
                    {
                        return None;
                    }
                    (production, sacrifice)
                }
                StaticAbilityFragment::TapMana {
                    recipients:
                        crate::cards::ManaRecipients::ControlledKindAndSubtype {
                            kinds: crate::cards::CREATURE_KIND,
                            subtype,
                        },
                    condition: None,
                    production,
                } if recipients == LayerSixRecipients::ControlledCreatureSubtype(subtype)
                    && world.object(source.card).zone == Zone::Battlefield =>
                {
                    (production, false)
                }
                _ => (world.static_tap_mana(source, id, *fragment, None)?, false),
            };
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: Vec::new(),
                mana: vec![GrantedManaAbility {
                    source,
                    production,
                    sacrifice,
                    subtype_derived: false,
                    origin: Some(mana_origin),
                }],
            });
        }
        StaticAbilityFragment::ControlledCreatureTrigger { .. }
        | StaticAbilityFragment::OwnedCommanderCreatureTrigger { .. }
        | StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger { .. }
        | StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger { .. }
        | StaticAbilityFragment::OpposingCreatureTargetTrigger { .. }
        | StaticAbilityFragment::ControlledArtifactCreatureTrigger { .. }
        | StaticAbilityFragment::OtherEnchantmentStepTrigger(_)
        | StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { .. }
        | StaticAbilityFragment::ControlledSubtypeCastTrigger { .. } => {
            // Homogeneous subtype grants already share fully qualified
            // layer-four recipients. Mixed groups still test each fragment.
            let ability = match (recipients, *fragment) {
                (
                    LayerSixRecipients::OpposingCreatures,
                    StaticAbilityFragment::OpposingCreatureTargetTrigger { ability },
                ) => ability,
                (
                    LayerSixRecipients::ControlledCreatureSubtype(qualified),
                    StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger {
                        subtype,
                        ability,
                    }
                    | StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger {
                        subtype,
                        ability,
                    },
                ) if qualified == subtype => ability,
                _ => world.controlled_trigger_ability(source, id, *fragment)?,
            };
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![triggered(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::SourceConditionalWard { .. }
        | StaticAbilityFragment::ConditionalWard { .. }
        | StaticAbilityFragment::CounterBearingPermanentWard { .. }
        | StaticAbilityFragment::ControlledPermanentWard { .. } => {
            let ability = world.conditional_ward_ability(source, id, *fragment)?;
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![triggered(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
            kinds,
            keywords,
            ward,
        } => {
            if !world.own_turn_source_or_controlled_creature_kind(source, id, kinds) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords,
                abilities: vec![triggered(ward)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
            other,
            keywords,
            ward,
        } => {
            if !world.controlled_transformed_matches(source, id, other) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords,
                abilities: vec![triggered(ward)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::SourceCelebrationCreatureForm {
            keywords,
            activation,
            ..
        } => {
            if id != source.card || !world.celebrating(provider.controller) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords,
                abilities: vec![activated(activation)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter(counter) => {
            if !own || world.kinds(id) & 1 == 0 || world.counter_count(id, counter) == 0 {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![key(GrantedAbilityKind::LinkedExileActivations)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::SourceEntryModeActivation { mode, ability } => {
            if id != source.card
                || provider.zone != Zone::Battlefield
                || entry_modes::active_mode(world, source) != Some(mode)
            {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![activated(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::SourceMaxSpeedActivation(ability)
        | StaticAbilityFragment::SourceConditionalActivation { ability, .. } => {
            if id != source.card
                || provider.card.activation(ability).source_zone() != provider.zone
                || match *fragment {
                    StaticAbilityFragment::SourceConditionalActivation { condition, .. } => {
                        world.value(condition, source.card) == 0
                    }
                    _ => world.game().state.players[provider.controller.index()].speed < 4,
                }
            {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![activated(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::SourceConditionalAttackTrigger { condition, ability }
        | StaticAbilityFragment::SourceConditionalDeathTrigger { condition, ability } => {
            if world.reference(id) != source || world.value(condition, source.card) == 0 {
                return None;
            }
            let instance = if matches!(
                fragment,
                StaticAbilityFragment::SourceConditionalDeathTrigger { .. }
            ) && matches!(
                provider.card.triggers()[usize::from(ability)]
                    .condition
                    .event(),
                TriggerCondition::SelfDies
                    | TriggerCondition::ReturnDeath(
                        crate::cards::ReturnDeathFilter::SourceWithoutCounter(_)
                    )
            ) {
                key(GrantedAbilityKind::ConditionalSelfDeathTemplate(ability))
            } else {
                triggered(ability)
            };
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![instance],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::HarnessedTrigger(ability) => {
            if id != source.card || !world.harnessed(source.card) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![triggered(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::AttachmentLookAtLibraryTop => {
            if !world.attached(source, id) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![key(GrantedAbilityKind::LookAtLibraryTop)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::AttachmentTrigger(ability)
        | StaticAbilityFragment::AttachmentConditionalTrigger { ability, .. }
        | StaticAbilityFragment::AttachmentActivation { ability, .. }
        | StaticAbilityFragment::AttachmentConditionalActivation { ability, .. }
        | StaticAbilityFragment::AttachmentManaActivation(ability) => {
            let grants_trigger = matches!(
                *fragment,
                StaticAbilityFragment::AttachmentTrigger(_)
                    | StaticAbilityFragment::AttachmentConditionalTrigger { .. }
            );
            let attached = if grants_trigger {
                world.attached_trigger_recipient(source, world.reference(id))
            } else {
                world.attached(source, id)
            };
            if !attached
                || matches!(*fragment, StaticAbilityFragment::AttachmentConditionalTrigger { condition, .. }
                    | StaticAbilityFragment::AttachmentConditionalActivation { condition, .. }
                    if world.value(condition, source.card) == 0)
            {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![if grants_trigger {
                    triggered(ability)
                } else {
                    activated(ability)
                }],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::AdditionalTriggers {
            scope: crate::cards::AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath,
            ..
        } => {
            if !world.is_equipment(source.card) || !world.attached(source, id) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![GrantedAbilityKey {
                    source,
                    kind: GrantedAbilityKind::EquippedCreatureDeathMultiplier,
                    granting_card: provider.card,
                    grantor_controller: provider.controller,
                    timestamp: time,
                    fragment: None,
                }],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::ControlledPermanentTargetTax { kinds, generic } => {
            if !own || world.kinds(id) & kinds == 0 {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![key(GrantedAbilityKind::TargetTax(generic))],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::ControlledPlaneswalkerAttackLimit => {
            if !own || world.kinds(id) & 64 == 0 {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![GrantedAbilityKey {
                    source,
                    kind: GrantedAbilityKind::PlaneswalkerAttackLimit,
                    granting_card: provider.card,
                    grantor_controller: provider.controller,
                    timestamp: time,
                    fragment: None,
                }],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::ControlledSubtypeActivation { subtype, ability }
        | StaticAbilityFragment::SubtypeActivation {
            subtype, ability, ..
        }
        | StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { subtype, ability } => {
            let eligible = match *fragment {
                StaticAbilityFragment::SubtypeActivation {
                    creatures_only,
                    controlled_only,
                    condition,
                    ..
                } => {
                    (!controlled_only || own)
                        && (!creatures_only || world.kinds(id) & 1 != 0)
                        && world.value(condition, source.card) != 0
                }
                StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. } => {
                    own && id != source.card
                }
                _ => own,
            };
            let subtype = provider.text_changes.subtype(subtype);
            if !eligible || !world.subtypes(id).has(world.definition(id), subtype) {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![activated(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::OtherCreaturesFood(ability) => {
            if world.reference(id) == source || world.kinds(id) & 1 == 0 {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![activated(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::ControlledPlaneswalkerActivation(ability)
        | StaticAbilityFragment::ControlledArtifactFood(ability)
        | StaticAbilityFragment::ControlledArtifactActivation(ability)
        | StaticAbilityFragment::ControlledLandActivation(ability)
        | StaticAbilityFragment::GraveyardArtifactActivation(ability)
        | StaticAbilityFragment::GraveyardCreatureScavenge(ability)
        | StaticAbilityFragment::HandCreatureActivation(ability)
        | StaticAbilityFragment::ControlledCreatureActivation(ability)
        | StaticAbilityFragment::ControlledNontokenCreatureActivation(ability)
        | StaticAbilityFragment::ControlledFaceDownCreatureActivation(ability) => {
            if required_zone != Zone::Battlefield
                && (!target.is_card() || target.owner != provider.controller)
            {
                return None;
            }
            let kinds = match fragment {
                StaticAbilityFragment::ControlledPlaneswalkerActivation(_) => 64,
                StaticAbilityFragment::ControlledLandActivation(_) => 2,
                StaticAbilityFragment::ControlledCreatureActivation(_)
                | StaticAbilityFragment::HandCreatureActivation(_)
                | StaticAbilityFragment::GraveyardCreatureScavenge(_) => 1,
                StaticAbilityFragment::ControlledNontokenCreatureActivation(_) => {
                    if target.is_token() {
                        return None;
                    }
                    1
                }
                StaticAbilityFragment::ControlledFaceDownCreatureActivation(_) => {
                    if !world.game().is_face_down(world.reference(id)) {
                        return None;
                    }
                    1
                }
                _ => 16,
            };
            if (required_zone == Zone::Battlefield && !own) || world.kinds(id) & kinds == 0 {
                return None;
            }
            return Some(LayerSixGrant {
                recipient: id,
                toxic: 0,
                condition: GrantCondition::Always,
                keywords: Keywords::NONE,
                abilities: vec![activated(ability)],
                mana: Vec::new(),
            });
        }
        StaticAbilityFragment::OpponentPlayerAttackerKeywords(keywords)
        | StaticAbilityFragment::EnchantedPlayerAttackerKeywords(keywords) => {
            let Some(CombatDefender::Player(defender)) = world.attacking_defender(id) else {
                return None;
            };
            let qualifies = match fragment {
                StaticAbilityFragment::EnchantedPlayerAttackerKeywords(_) => {
                    provider.attached_to_player == Some(defender)
                }
                _ => defender != provider.controller,
            };
            if world.kinds(id) & 1 == 0 || !qualifies {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ConditionalEquippedCreatureKeywords {
            condition,
            keywords,
        } => {
            if !own
                || world.kinds(id) & 1 == 0
                || !world.equipped(id)
                || world.value(condition, source.card) == 0
            {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ControlledEquippedCreatureKeywords(keywords) => {
            if !own || world.kinds(id) & 1 == 0 || !world.equipped(id) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ControlledTappedKeywords { other, keywords }
        | StaticAbilityFragment::ControlledUntappedCreatureKeywords { other, keywords } => {
            let tapped = matches!(
                fragment,
                StaticAbilityFragment::ControlledTappedKeywords { .. }
            );
            if !own
                || target.tapped != tapped
                || world.kinds(id) & 1 == 0
                || (other && id == source.card)
            {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(keywords) => {
            if !world.other_controlled_legendary_creature(source, id) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(keywords) => {
            if !world.controlled_multicolored_creature(source, id) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords {
            condition,
            keywords,
        } => {
            if !world.other_tapped_legendary_creature_applies(source, id, condition) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
        | StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
        | StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. } => {
            controlled_subtype_keywords(world, *fragment, source, id)?
        }
        StaticAbilityFragment::GrantRiotToOtherControlledSubtype(subtype) => {
            if !own || id == source.card || !world.subtypes(id).has(world.definition(id), subtype) {
                return None;
            }
            Keywords::RIOT
        }
        StaticAbilityFragment::ControlledUntappedSubtypeKeywords { subtype, keywords } => {
            if !own || target.tapped || !world.subtypes(id).has(world.definition(id), subtype) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::DeathBaronLord => {
            if !world.death_baron_applies(source, id) {
                return None;
            }
            Keywords::DEATHTOUCH
        }
        StaticAbilityFragment::PlusOnePlacedKeywords { filter, keywords } => {
            if !world.placement_history_recipient(source, filter, id) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::SourcePlusOnePlacedKeywords(keywords) => {
            if id != source.card || !world.plus_one_placed_this_turn(source, provider.controller) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::SourceCounterSubtype {
            kind,
            minimum,
            keywords,
            ..
        } => {
            if id != source.card || world.counter_count(source.card, kind) < minimum {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::SourceAdditionalCreature { keywords, .. } if id == source.card => {
            keywords
        }
        StaticAbilityFragment::SourceCounterCreature {
            own_turn,
            kind,
            minimum,
            keywords,
            ..
        } => {
            if id != source.card
                || (own_turn && provider.controller != world.game().state.active)
                || world.counter_count(source.card, kind) < minimum
            {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::CounterKeywords(grant)
        | StaticAbilityFragment::CounterRule(grant) => counter_keywords(world, source, id, grant)?,
        StaticAbilityFragment::KeywordGrant(grant)
        | StaticAbilityFragment::StaticRuleGrant(grant) => {
            let same = world.reference(id) == source;
            if (grant.source_only() && !same)
                || !grant.matches_characteristics_with(
                    world.definition(id),
                    target.is_token(),
                    world.kinds(id),
                    subtypes,
                    own,
                    same,
                    || world.attacking(id),
                    provider.controller == world.game().state.active,
                )
            {
                return None;
            }
            provider.text_changes.keywords(grant.keywords)
        }
        StaticAbilityFragment::ChosenTypeKeywords(keywords)
        | StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(keywords) => {
            if matches!(
                fragment,
                StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(_)
            ) && !world.has_citys_blessing(provider.controller)
            {
                return None;
            }
            let Some(EntryChoiceValue::CreatureType(creature_type)) = world.entry_value(source)
            else {
                return None;
            };
            if !own
                || world.kinds(id) & 1 == 0
                || !world.subtypes(id).has(target.card, creature_type.name())
            {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ProtectionFromChosenManaValueParity => {
            if world.reference(id) != source {
                return None;
            }
            match world.entry_value(source) {
                Some(EntryChoiceValue::ManaValueParity(ManaValueParity::Odd)) => {
                    Keywords::PROTECTION_ODD
                }
                Some(EntryChoiceValue::ManaValueParity(ManaValueParity::Even)) => {
                    Keywords::PROTECTION_EVEN
                }
                _ => return None,
            }
        }
        StaticAbilityFragment::EntryChosenPermanentKeywords(keywords) => {
            if world.entry_value(source) != Some(EntryChoiceValue::Object(world.reference(id))) {
                return None;
            }
            keywords
        }
        StaticAbilityFragment::ChosenPlaneswalkerHexproof => {
            if !world.chosen_controlled_planeswalker(source, id) {
                return None;
            }
            Keywords::HEXPROOF
        }
        StaticAbilityFragment::LiveKeywords(_, effect) => {
            if !world.live_applies(source, &effect, id) {
                return None;
            }
            effect.keywords
        }
        _ => return None,
    };
    Some(LayerSixGrant {
        recipient: id,
        toxic: 0,
        condition: GrantCondition::Always,
        keywords,
        abilities: Vec::new(),
        mana: Vec::new(),
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn evaluate_if_needed<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Option<Rc<AbilityEvaluation>> {
    let needed = current(world, |view| view.needed)
        .flatten()
        .unwrap_or_else(|| {
            // Repeated grants share the recipient walk in layer six.
            // This lookup optimization does not change auto-tap admission.
            let needed = world.has_ability_removal() || other_ability_effects(world, true);
            current(world, |view| view.needed = Some(needed));
            needed
        });
    needed.then(|| evaluate_abilities(world))
}

/// Presence is independent of activation timing, available mana, and targets.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_graveyard_activation_grant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    world.object(id).zone == Zone::Graveyard
        && (!embalm::abilities(world, id).is_empty()
            || evaluate_if_needed(world).is_some_and(|evaluation| {
                evaluation
                    .result
                    .has_shared_activation(id, world.object(id).owner)
                    || evaluation.result.objects[id as usize]
                        .grants
                        .iter()
                        .any(|grant| matches!(grant.kind, GrantedAbilityKind::ActivatedTemplate(_)))
            }))
}

/// CR 113.11. A resolution cannot create a grant while that keyword
/// is prohibited. Freeze the whole recipient set before recording any
/// grants, without running the full layer on ordinary boards.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct KeywordProhibitions(Option<Rc<AbilityEvaluation>>);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl KeywordProhibitions {
    pub(super) fn for_grant<W: CharacteristicWorld + ?Sized>(
        world: &W,
        keywords: Keywords,
    ) -> Self {
        let relevant = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::OpposingCreatureKeywordProhibition(mask)
                if ability_order::removed_keywords(*mask).intersects(keywords))
        };
        let present = keywords != Keywords::NONE
            && world.static_sources().iter().any(|&id| {
                legality_work::charge(1);
                let source = world.object(id);
                source.zone == Zone::Battlefield && source.card.static_fragments().any(relevant)
            });
        Self(present.then(|| evaluate_abilities(world)))
    }

    pub(super) fn allowed(&self, id: CardId, keywords: Keywords) -> Keywords {
        self.0.as_ref().map_or(keywords, |evaluation| {
            keywords.without(evaluation.result.objects[id as usize].prohibited_keywords)
        })
    }
}

/// The same removal check gates both the layers and each producer's
/// intrinsic and granted mana. Keep it local to this immutable world.
pub(super) fn has_ability_removal<W: CharacteristicWorld + ?Sized>(
    world: &W,
    compute: impl FnOnce() -> bool,
) -> bool {
    if let Some(removal) = current(world, |view| view.removal).flatten() {
        return removal;
    }
    let removal = compute();
    current(world, |view| view.removal = Some(removal));
    removal
}

/// The active player's prohibition is independent of the prospective face.
pub(super) fn opponent_face_up_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
    compute: impl FnOnce() -> bool,
) -> bool {
    if let Some(blocked) = current(world, |view| view.opponent_face_up_prohibited).flatten() {
        return blocked;
    }
    let blocked = compute();
    current(world, |view| {
        view.opponent_face_up_prohibited = Some(blocked)
    });
    blocked
}

/// Exact attachment links survive the status change. A color test uses
/// the prospective face, even when the current colorless body is unaffected.
#[derive(Default, Clone, Copy)]
struct FaceUpTarget {
    removed: bool,
    creature: bool,
    colors: u8,
    complex: bool,
}

#[derive(Default)]
struct FaceUpRemovals {
    targets: linear::IdMap<FaceUpTarget>,
    lands: bool,
    tokens: bool,
    enchanted_players: u8,
    counters: Vec<CounterKind>,
    complex: bool,
}

impl FaceUpRemovals {
    fn target(&mut self, recipient: ObjectRef) -> &mut FaceUpTarget {
        self.targets.entry(linear::identity(Some(recipient)))
    }

    fn check_counter(&mut self, counter: CounterKind) {
        // At most CounterKind::ALL.len() distinct predicates, independent
        // of how many providers ask about the same counter.
        if !self.counters.contains(&counter) {
            self.counters.push(counter);
        }
    }

    fn collect(game: &Game) -> Self {
        use StaticAbilityFragment as Fragment;
        let mut found = Self {
            lands: subtypes::nonbasic_land_type_setters(game).next().is_some(),
            ..Self::default()
        };
        let Some(roles) = game.roles() else {
            return found;
        };
        for row in &roles.resolved_ability_modifications {
            if return_ability_modification::active(game, row) {
                found.target(row.recipient).removed = true;
            }
        }
        for row in &roles.source_linked_effects {
            if row.kind.removes_abilities() && source_linked_effects::active(game, row) {
                found.target(row.recipient).removed = true;
            }
        }
        for row in &roles.basic_land_types {
            if row.replace {
                found.target(row.recipient).complex = true;
            }
        }
        if let Some(merged) = &roles.merged {
            for row in merged.iter() {
                found.target(row.object).complex = true;
            }
        }

        // A plain prospective creature contributes no layer-six provider.
        // Whether another effect has suppressed the Aura itself can therefore
        // be checked once on the unchanged board, even for empty recipient sets.
        let layers = std::cell::LazyCell::new(|| evaluate_abilities(game));
        for &source in &roles.ability_removal_sources {
            let provider = game.object(source.card);
            if provider.zone != Zone::Battlefield || game.reference(source.card) != source {
                continue;
            }
            for (index, group) in provider.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    match fragment {
                        Fragment::BlankOpposingNamedLands | Fragment::LandsLoseNonmanaAbilities => {
                            found.lands = true;
                        }
                        Fragment::LoyaltyPlaneswalkerCreature => {
                            found.check_counter(CounterKind::Loyalty);
                        }
                        Fragment::RemoveAttachedAbilities => {
                            if let Some(target) = provider.attached_to
                                && layers.group_available(source, index)
                            {
                                found.target(target).removed = true;
                            }
                        }
                        Fragment::RemoveLiveAbilities(effect) => match effect.recipients {
                            LiveStatRecipients::Attached
                            | LiveStatRecipients::AttachedOfColor(_) => {
                                let Some(target) = provider.attached_to else {
                                    continue;
                                };
                                if !layers.group_available(source, index) {
                                    continue;
                                }
                                let row = found.target(target);
                                if effect.condition.is_some() {
                                    row.complex = true;
                                } else if let LiveStatRecipients::AttachedOfColor(color) =
                                    effect.recipients
                                {
                                    row.colors |= 1 << provider.text_changes.color(color).index();
                                } else {
                                    row.creature = true;
                                }
                            }
                            LiveStatRecipients::EnchantedPlayerCreatures
                                if effect.condition.is_none() =>
                            {
                                if let Some(player) = provider.attached_to_player
                                    && layers.group_available(source, index)
                                {
                                    found.enchanted_players |= 1 << player.index();
                                }
                            }
                            LiveStatRecipients::ControlledCreatureTokens
                            | LiveStatRecipients::CreatureTokens => found.tokens = true,
                            LiveStatRecipients::CreaturesWithoutSubtypeWithCounter {
                                counter,
                                ..
                            }
                            | LiveStatRecipients::ControlledCreaturesWithCounter(counter) => {
                                found.check_counter(counter)
                            }
                            _ => found.complex = true,
                        },
                        _ => {}
                    }
                }
            }
        }
        found
    }

    /// None requests full projection for a change that could affect the
    /// provider set, a membership predicate, or the type timeline itself.
    fn available(&self, game: &Game, object: ObjectRef, recipe: CopyRecipe) -> Option<bool> {
        let row = self
            .targets
            .get(linear::identity(Some(object)))
            .copied()
            .unwrap_or_default();
        if self.complex
            || row.complex
            || self.tokens && (game.object(object.card).is_token() || recipe.definition.is_token())
            || legality_work::rows(&self.counters)
                .iter()
                .any(|&kind| game.counter_count(object.card, kind) != 0)
        {
            return None;
        }
        let creature = row.creature
            || self.enchanted_players & (1 << game.object(object.card).controller.index()) != 0;
        if !self.lands && !creature && row.colors == 0 && !row.removed {
            return Some(true);
        }
        // An ordinary creature retains its original type mask through the
        // status change. Its existing layer-four effects still apply.
        if recipe.kinds() != crate::cards::CREATURE_KIND
            || game.definition(object.card).kind_mask() != crate::cards::CREATURE_KIND
            || recipe.definition.has_subtype("Vehicle")
            || recipe
                .definition
                .static_ability_groups()
                .iter()
                .any(|group| group.first_layer < AbilityLayer::Ability)
        {
            return None;
        }
        if row.removed {
            return Some(false);
        }
        let kinds = game.kinds(object.card);
        if self.lands && kinds & crate::cards::LAND_KIND != 0 {
            return None;
        }
        if kinds & crate::cards::CREATURE_KIND != 0 {
            if creature {
                return Some(false);
            }
            if row.colors != 0 {
                let colors = characteristic_layers::colors_with_base(game, object.card, || {
                    recipe.copiable_colors()
                });
                return Some(colors & row.colors == 0);
            }
        }
        Some(true)
    }
}

pub(super) fn face_up_abilities_available(
    game: &Game,
    object: ObjectRef,
    recipe: CopyRecipe,
) -> Option<bool> {
    let removals = current(game, |view| view.face_up_removals.clone())
        .flatten()
        .unwrap_or_else(|| {
            let rows = Rc::new(FaceUpRemovals::collect(game));
            current(game, |view| view.face_up_removals = Some(Rc::clone(&rows)));
            rows
        });
    removals.available(game, object, recipe)
}

pub(super) fn needs_ability_evaluation<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    world.has_ability_removal() || has_other_ability_effects(world)
}

// A chosen basic land type replaces abilities only on that land. Pricing
// can admit that case on a bounded board, but no other layer exception.
pub(super) fn has_other_ability_effects<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    other_ability_effects(world, false)
}

// Only an exact controlled subtype predicate can share the layer-six
// keyword and layer-seven bonus indexes. Preserve the creature requirement.
pub(super) fn controlled_subtype_filter(
    filter: CreatureFilter,
) -> Option<(crate::cards::CreatureType, bool)> {
    let name = filter.subtype?;
    let expected = CreatureFilter {
        other: filter.other,
        required_kinds: filter.required_kinds,
        ..CreatureFilter::YOURS.with_subtype(name)
    };
    if filter != expected || !matches!(filter.required_kinds, 0 | crate::cards::CREATURE_KIND) {
        return None;
    }
    Some((
        crate::cards::CreatureType::from_name(name)?,
        filter.required_kinds != 0,
    ))
}

// A fixed stat bonus can be part of the same printed ability. In that
// case the shared grant still records whether the group started in layer
// six, which governs its later stat fragment.
fn shared_creature_keywords(
    fragments: &[StaticAbilityFragment],
) -> Option<(Keywords, bool, KeywordCohort)> {
    use crate::cards::{CREATURE_KIND, KeywordGrant, KeywordRecipients};
    let mut grant = None;
    for fragment in fragments {
        match *fragment {
            StaticAbilityFragment::KeywordGrant(KeywordGrant {
                recipients,
                condition: None,
                own_turn: false,
                keywords,
            }) if grant.is_none()
                && !keywords.intersects(Keywords::DECAYED.union(Keywords::RIOT)) =>
            {
                let (other, cohort) = match recipients {
                    KeywordRecipients::ControlledPermanents {
                        kinds: CREATURE_KIND,
                        other,
                    } => (other, KeywordCohort::Creatures),
                    KeywordRecipients::Matching(filter) => {
                        let attackers = CreatureFilter {
                            other: filter.other,
                            attacking: true,
                            ..CreatureFilter::YOURS
                        };
                        let cohort = if filter == attackers {
                            KeywordCohort::Attacking
                        } else {
                            let (kind, creature_only) = controlled_subtype_filter(filter)?;
                            KeywordCohort::Subtype {
                                kind,
                                creature_only,
                            }
                        };
                        (filter.other, cohort)
                    }
                    _ => return None,
                };
                grant = Some((keywords, other, cohort));
            }
            StaticAbilityFragment::CreatureGroupBonus { .. } => {}
            _ => return None,
        }
    }
    grant
}

fn other_ability_effects<W: CharacteristicWorld + ?Sized>(world: &W, share_grants: bool) -> bool {
    let mut seen_counter_grant = false;
    let mut seen_creature_grant = false;
    returned_auras::has_rows(world)
        || world.game().state.linked_choices.as_ref().is_some_and(|state| {
            state.links.iter().any(|link| {
                let id = link.source.card;
                world.reference(id) == link.source
                    && world.object(id).zone == Zone::Battlefield
                    && world.definition(id).static_fragments().any(|fragment| {
                            matches!(fragment, StaticAbilityFragment::LinkedExileKeywords(_) | StaticAbilityFragment::AttachedLinkedExileKeywords(_))
                        })
            })
        })
        || world.game().state.self_granted_abilities.as_ref().is_some_and(|rows| {
            rows.iter().any(|grant| {
                let game = world.game();
                let recipient = world.object(grant.recipient.card);
                let applies = match grant.kind {
                    SelfGrantedAbilityKind::OwnTurnFirstStrike => recipient.controller == game.state.active,
                    SelfGrantedAbilityKind::OtherControlledCreatureKeywords(_) => true,
                    _ => grant.source_control.is_some(),
                };
                applies && recipient.zone == Zone::Battlefield
                    && world.reference(grant.recipient.card) == grant.recipient
                    && grant.expires_turn.is_none_or(|turn| turn == game.state.turn)
            })
        })
        || world.static_sources().iter().any(|&id| {
            let source = world.object(id);
            (source.zone == Zone::Battlefield
                || source.zone == Zone::Command && source.card.is_emblem())
                && source.card.static_fragments().any(|fragment| {
                        (matches!(fragment, StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(_))
                            && world.has_citys_blessing(source.controller)) || matches!(fragment, StaticAbilityFragment::ChosenTypeKeywords(_) | StaticAbilityFragment::EntryChosenPermanentKeywords(_) | StaticAbilityFragment::ProtectionFromChosenManaValueParity | StaticAbilityFragment::OtherControlledSubtypeToxic { .. } | StaticAbilityFragment::AttachmentToxic(_) | StaticAbilityFragment::AttachmentProtectionFromSubtype(_) | StaticAbilityFragment::AttachmentColorProtectionPreservingAuras | StaticAbilityFragment::OtherControlledSubtypeProtection { .. } | StaticAbilityFragment::ControlledToxicCreatureKeywords { .. })
                    })
        })
        || world.static_sources().iter().any(|&id| {
            let source = world.object(id);
            (source.zone == Zone::Battlefield
                || source.zone == Zone::Command && source.card.is_emblem())
                && (source.card.static_fragments().any(|fragment| matches!(
                        fragment,
                        StaticAbilityFragment::SourceEntryModeActivation { .. }
                            | StaticAbilityFragment::AttachedIntimidate
                            | StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_)
                        | StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
                            | StaticAbilityFragment::CounterRule(..)
                            | StaticAbilityFragment::SourceMaxSpeedActivation(_)
                            | StaticAbilityFragment::SourceConditionalActivation {..}
                            | StaticAbilityFragment::SourceConditionalAttackTrigger { .. }
                            | StaticAbilityFragment::SourceConditionalDeathTrigger { .. }
                            | StaticAbilityFragment::OwnedCommanderCreatureTrigger { .. }
                            | StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger { .. }
                            | StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger { .. }
                            | StaticAbilityFragment::OpposingCreatureTargetTrigger { .. }
                            | StaticAbilityFragment::OpposingCreatureKeywordProhibition(_)
                            | StaticAbilityFragment::ChosenPlaneswalkerHexproof
                            | StaticAbilityFragment::ControlledPlaneswalkerActivation(_)
                            | StaticAbilityFragment::ControlledArtifactFood(_)
                            | StaticAbilityFragment::OtherCreaturesFood(_)
                            | StaticAbilityFragment::ControlledArtifactActivation(_)
                            | StaticAbilityFragment::ControlledLandActivation(_)
                            | StaticAbilityFragment::GraveyardArtifactActivation(_)
                            | StaticAbilityFragment::GraveyardCreatureScavenge(_)
                            | StaticAbilityFragment::HandCreatureActivation(_)
                            | StaticAbilityFragment::ControlledCreatureActivation(_)
                        | StaticAbilityFragment::ControlledCreatureKeywordActivation { .. }
                        | StaticAbilityFragment::ControlledCreatureKeywordGrant { .. }
                        // The full layer visits only the source for a self grant
                        // and shares one colorless inventory across providers.
                        | StaticAbilityFragment::KeywordGrant(crate::cards::KeywordGrant {
                            condition: Some(StatValue::OtherControlledColorlessCreatures),
                            ..
                        })
                        | StaticAbilityFragment::OtherControlledCreatureKeywordGrant { .. }
                            | StaticAbilityFragment::ControlledSubtypeActivation { .. }
                            | StaticAbilityFragment::SubtypeActivation { .. }
                            | StaticAbilityFragment::ControlledNontokenCreatureActivation(_)
                            | StaticAbilityFragment::ControlledFaceDownCreatureActivation(_)
                            | StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. }
                            | StaticAbilityFragment::ControlledPermanentTargetTax { .. }
                        | StaticAbilityFragment::ControlledPlaneswalkerAttackLimit
                            | StaticAbilityFragment::OpponentPlayerAttackerKeywords(_) | StaticAbilityFragment::EnchantedPlayerAttackerKeywords(_)
                    ) || (share_grants && matches!(
                        fragment, StaticAbilityFragment::CounterKeywords(grant)
                        if grant.kind == Some(CounterKind::PlusOne)
                    ) && std::mem::replace(&mut seen_counter_grant, true))
                        || (matches!(fragment, StaticAbilityFragment::EntryMode(_)) && source.card.has_layer6_provider())
                        || (matches!(fragment, StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter(_))
                            && borrowed_activations::has_shared_links(world))
                        || (matches!(fragment, StaticAbilityFragment::SourceCelebrationCreatureForm { .. })
                            && world.celebrating(source.controller)))
                || share_grants && source.card.static_ability_groups().iter().any(|group| {
                    shared_creature_keywords(group.fragments).is_some()
                        && std::mem::replace(&mut seen_creature_grant, true)
                }))
        })
        || world.static_sources().iter().any(|&id| {
            let source = world.object(id);
            source.zone == Zone::Battlefield
                && source.attached_to.is_some_and(|recipient| world.attacking(recipient.card))
                && source.card.static_fragments().any(|fragment| {
                        matches!(fragment, StaticAbilityFragment::AttachmentAttackingKeywords(_))
                    })
        })
        // External attachment rules must participate even without ability removal.
        // They are deliberately absent from EquipmentSpec's granted abilities.
        || world.attachment_sources().iter().any(|&id| {
            let source = world.object(id);
            source.zone == Zone::Battlefield
                && source.attached_to.is_some()
                && source.card.static_fragments().any(|fragment| match fragment {
                        StaticAbilityFragment::AttachmentRule(_)
                        | StaticAbilityFragment::AttachmentConditionalActivation { .. }
                        | StaticAbilityFragment::AttachmentConditionalTrigger { .. }
                        | StaticAbilityFragment::AttachmentManaActivation(_)
                        | StaticAbilityFragment::RemoveAttachedKeywords(_)
                        | StaticAbilityFragment::RemoveAttachedKeywordsIf { .. } => true,
                        StaticAbilityFragment::AttachmentEntryTurnKeywords(_) => {
                            world.entered_this_turn(world.reference(id))
                        }
                        _ => false,
                    })
        }) || world.roles().is_some_and(|r| {
        r.harnessed.iter().any(|reference| {
            world.reference(reference.card) == *reference
                && world.object(reference.card).zone == Zone::Battlefield
                && world
                    .object(reference.card)
                    .card
                    .static_fragments()
                    .any(|fragment| matches!(fragment, StaticAbilityFragment::HarnessedTrigger(_)))
        }) || r.source_linked_effects.iter().any(|row| {
            matches!(
                row.kind,
                SourceLinkedEffectKind::GrantHexproof
                    | SourceLinkedEffectKind::GrantKeywordsWhileSourceControlled(_)
            ) && source_linked_effects::active(world, row)
        }) || r.keyword_effects.iter().any(|row| {
            (matches!(
                world.object(row.recipient.card).zone,
                Zone::Battlefield | Zone::Stack
            ) || matches!(row.origin, KeywordEffectOrigin::Counter { .. }))
                && keyword_counters::applies(world, row)
                && world.reference(row.recipient.card) == row.recipient
        }) || r.animations.iter().any(|row| {
            row.keywords != Keywords::NONE
                && world.object(row.object.card).zone == Zone::Battlefield
                && world.reference(row.object.card) == row.object
        })
    })
}

// Tests count full evaluations to guard the cost of whole-board scans.
#[cfg(feature = "test-support")]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
std::thread_local! {
    pub(super) static EVALUATION_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SUBTYPE_SCANS: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn evaluate_abilities<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<AbilityEvaluation> {
    shared_layers(world, false)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn evaluate_inherited<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> Rc<AbilityEvaluation> {
    // Inheritance grants only activated abilities. It cannot change an ordinary
    // keyword, printed-ability, or static-effect availability query.
    shared_layers(world, true)
}

fn basic_land_mana(source: ObjectRef, color: usize) -> GrantedManaAbility {
    let mut production = [0; 6];
    production[color] = 1;
    GrantedManaAbility {
        source,
        production: ManaProduction::Fixed(production),
        sacrifice: false,
        subtype_derived: true,
        origin: Some(ManaGrantOrigin::BasicLandType(color as u8)),
    }
}

fn evaluate<W: CharacteristicWorld + ?Sized>(
    world: &W,
    include_inheritance: bool,
) -> AbilityEvaluation {
    #[cfg(feature = "test-support")]
    EVALUATION_COUNT.with(|count| count.set(count.get() + 1));
    let game = world.game();
    let mut effects = Vec::new();
    let mut reads_granted_keywords = false;
    let mut groups = Vec::new();
    let LayerBuffers {
        mut objects,
        mut first_group,
    } = SPARE_LAYERS
        .try_with(std::cell::Cell::take)
        .unwrap_or_default();
    legality_work::grow_with(&mut first_group, game.state.objects.len(), || 0);
    let times = std::cell::LazyCell::new(|| {
        let mut times = legality_work::table(None, game.state.objects.len());
        if let Some(roles) = world.roles() {
            for row in &roles.ability_timestamps {
                if world.reference(row.source.card) == row.source {
                    times[row.source.card as usize].get_or_insert(row.timestamp);
                }
            }
        }
        times
    });
    // Preserve the original work allowance for bounded legality queries.
    if legality_work::metered() {
        std::cell::LazyCell::force(&times);
    }
    let provider_time = |source: ObjectRef| {
        times[source.card as usize]
            .or_rollback("layer6 static provider has a shared entry/attachment timestamp")
    };
    // The same subtype may be granted several independent triggers. Scan
    // each seat and subtype once, then emit only the actual grant instances.
    let mut subtype_recipients = std::collections::BTreeMap::new();
    let mut equipped_bonuses = Vec::new();
    let named_land_recipients =
        std::cell::LazyCell::new(|| subtypes::NamedLandRecipients::collect(world));
    let loyalty_creature_recipients = std::cell::LazyCell::new(|| {
        let mut recipients = linear::IdMap::<Vec<CardId>>::default();
        for id in 0..game.state.objects.len() {
            legality_work::charge(1);
            let id = id as CardId;
            for timestamp in characteristic_layers::loyalty_creature_applications(world, id) {
                recipients.entry(u128::from(timestamp)).push(id);
            }
        }
        recipients
    });
    let effective_lands = std::cell::LazyCell::new(|| {
        legality_work::charge(game.state.objects.len());
        legality_work::land_nonmana_rows(game.state.objects.len());
        Rc::new(SharedAbilityRecipients::new(
            game.state.objects.len(),
            (0..game.state.objects.len())
                .map(|id| id as CardId)
                .filter(|&id| {
                    world.object(id).zone == Zone::Battlefield && world.kinds(id) & 2 != 0
                })
                .collect(),
            true,
        ))
    });
    let controlled_creatures = [Player::P0, Player::P1].map(|player| {
        std::cell::LazyCell::new(move || {
            legality_work::charge(game.state.objects.len());
            legality_work::enchanted_player_layer_rows(game.state.objects.len());
            #[cfg(feature = "test-support")]
            {
                let (read, found) = CREATURE_GRANT_ROWS.get();
                CREATURE_GRANT_ROWS.set((read.saturating_add(game.state.objects.len()), found));
            }
            Rc::new(SharedAbilityRecipients::new(
                game.state.objects.len(),
                (0..game.state.objects.len())
                    .map(|i| i as CardId)
                    .filter(|&id| {
                        let target = world.object(id);
                        target.zone == Zone::Battlefield
                            && target.controller == player
                            && world.kinds(id) & 1 != 0
                    })
                    .collect(),
                false,
            ))
        })
    });
    objects.extend(game.state.objects.iter().enumerate().map(|(i, _)| {
        let object = world.object(i as CardId);
        let intrinsic = if object.zone == Zone::Stack {
            game.effective_spell_card(i as CardId).keywords()
        } else {
            world.intrinsic_keywords(i as CardId)
        };
        let copied = if object.zone == Zone::Stack {
            Keywords::NONE
        } else {
            world.copied_keywords(i as CardId)
        };
        LayerSixObject {
            printed: true,
            printed_mana: true,
            printed_keywords: intrinsic,
            prohibited_keywords: Keywords::NONE,
            granted_keywords: Keywords::NONE,
            keywords: intrinsic.union(copied),
            decayed_instances: usize::from(intrinsic.contains(Keywords::DECAYED))
                + usize::from(copied.contains(Keywords::DECAYED)),
            granted_decayed_instances: 0,
            riot_instances: usize::from(intrinsic.contains(Keywords::RIOT))
                + usize::from(copied.contains(Keywords::RIOT)),
            granted_riot_instances: 0,
            granted_toxic: 0,
            grants: Default::default(),
            self_grants: Default::default(),
            inherited: Default::default(),
            mana: Default::default(),
        }
    }));
    for (i, layer) in objects.iter_mut().enumerate() {
        let id = i as CardId;
        let object = world.object(id);
        if object.zone != Zone::Battlefield
            && !(object.zone == Zone::Command && object.card.is_emblem())
        {
            continue;
        }
        let source = world.reference(id);
        // The native grants and timestamped changes must use the same layer-four
        // result. Keep it local to this object in this actual or projected world.
        let timeline = subtypes::basic_land_timeline(world, id);
        if object.zone == Zone::Battlefield {
            if timeline.has_events {
                for kind in crate::cards::BasicLandType::ALL {
                    if timeline.initial_types & (1 << kind.index()) != 0 {
                        layer.mana.push(basic_land_mana(source, kind.index()));
                    }
                }
            } else if world.kinds(id) & 2 != 0 {
                for color in world.subtypes(id).basic_land_colors(object.card) {
                    layer.mana.push(basic_land_mana(source, color));
                }
            }
        }
        for (timestamp, change) in timeline.ability_changes {
            let action = match change {
                subtypes::BasicLandAbilityChange::Remove => LayerSixAction::RemoveSubtypeMana,
                subtypes::BasicLandAbilityChange::Add(kind)
                | subtypes::BasicLandAbilityChange::Set(kind) => {
                    let grants = vec![LayerSixGrant {
                        recipient: id,
                        toxic: 0,
                        condition: GrantCondition::Always,
                        keywords: Keywords::NONE,
                        abilities: Vec::new(),
                        mana: vec![basic_land_mana(source, kind.index())],
                    }];
                    if matches!(change, subtypes::BasicLandAbilityChange::Set(_)) {
                        LayerSixAction::RemovePrintedAndGrant(grants)
                    } else {
                        LayerSixAction::GrantEach(grants)
                    }
                }
            };
            effects.push(LayerSixEffect {
                provider: None,
                started_earlier: true,
                timestamp,
                recipients: vec![id],
                action,
            });
        }
        first_group[i] = groups.len();
        for (group, origin) in world
            .recipe(id)
            .definition
            .static_ability_groups()
            .iter()
            .enumerate()
        {
            let enabled = entry_modes::group_enabled(world, source, origin);
            let removes_attachment = origin
                .fragments
                .iter()
                .any(|f| matches!(f, StaticAbilityFragment::RemoveAttachedAbilities));
            let removes_loyalty_creature = origin.fragments.iter().any(|fragment| {
                matches!(fragment, StaticAbilityFragment::LoyaltyPlaneswalkerCreature)
            });
            let live_removal = origin.fragments.iter().find_map(|fragment| match fragment {
                StaticAbilityFragment::RemoveLiveAbilities(effect) => Some(effect),
                _ => None,
            });
            let removes_named_lands = origin
                .fragments
                .iter()
                .any(|fragment| matches!(fragment, StaticAbilityFragment::BlankOpposingNamedLands));
            let removes_land_nonmana = origin.fragments.iter().any(|fragment| {
                matches!(fragment, StaticAbilityFragment::LandsLoseNonmanaAbilities)
            });
            let removes = removes_attachment
                || removes_loyalty_creature
                || live_removal.is_some()
                || removes_named_lands;
            let removed_keywords =
                origin
                    .fragments
                    .iter()
                    .fold(Keywords::NONE, |removed, fragment| match *fragment {
                        StaticAbilityFragment::RemoveAttachedKeywords(keywords) => {
                            removed.union(keywords)
                        }
                        StaticAbilityFragment::RemoveAttachedKeywordsIf {
                            condition,
                            keywords,
                        } if world.value(condition, id) != 0 => removed.union(keywords),
                        _ => removed,
                    });
            let grants = origin
                .fragments
                .iter()
                .filter_map(grant_recipients)
                .reduce(|a, b| {
                    if a == b {
                        a
                    } else {
                        LayerSixRecipients::General
                    }
                });
            let provides = grants.is_some();
            let removes_keywords = removed_keywords != Keywords::NONE;
            let inheritance = (include_inheritance && enabled)
                .then(|| {
                    origin.fragments.iter().find_map(|fragment| match fragment {
                        StaticAbilityFragment::InheritControlledCreatureActivations => {
                            Some((inherited_activations::donors(world, id, false), vec![id], false, inherited_activations::AbilityFilter::All))
                        }
                        StaticAbilityFragment::InheritLibraryTopActivations(subtype) => {
                            inherited_activations::library_top_donor(world, id, subtype)
                                .map(|donor| (vec![donor], vec![id], false, inherited_activations::AbilityFilter::All))
                        }
                        StaticAbilityFragment::InheritOpposingCreatureActivationsWithAnyColor => {
                            Some((inherited_activations::donors(world, id, true), vec![id], true, inherited_activations::AbilityFilter::All))
                        }
                        StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor => {
                            let Some(EntryChoiceValue::Object(donor)) = world.entry_value(source) else { return None };
                            (world.object(donor.card).zone == Zone::Battlefield && world.reference(donor.card) == donor)
                                .then(|| (vec![donor.card], vec![id], true, inherited_activations::AbilityFilter::Nonloyalty))
                        }
                        StaticAbilityFragment::InheritOtherPlaneswalkerLoyaltyAbilities => {
                            let donors = (0..game.state.objects.len()).map(|i| i as CardId).filter(|&other| {
                                other != id
                                    && world.object(other).zone == Zone::Battlefield
                                    && world.kinds(other) & crate::cards::PLANESWALKER_KIND != 0
                            }).collect();
                            Some((donors, vec![id], false, inherited_activations::AbilityFilter::Loyalty))
                        }
                        StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities => {
                            let recipients = (0..game.state.objects.len()).map(|i|i as CardId).filter(|&other| {
                                other != id && world.object(other).zone == Zone::Battlefield
                                    && world.object(other).controller == world.object(id).controller
                                    && world.kinds(other) & 64 != 0
                            }).collect();
                            Some((vec![id], recipients, false, inherited_activations::AbilityFilter::Loyalty))
                        }
                        _ => None,
                    })
                })
                .flatten();
            let inherited = if let Some((donors, recipients, spend_any_color, filter)) = inheritance
            {
                let index = effects.len();
                effects.push(LayerSixEffect {
                    provider: Some(id),
                    started_earlier: origin.first_layer < AbilityLayer::Ability,
                    timestamp: provider_time(source),
                    recipients,
                    action: LayerSixAction::InheritActivations {
                        line: origin.line,
                        donors,
                        spend_any_color,
                        filter,
                    },
                });
                Some(index)
            } else {
                None
            };
            // Redundant grants and prohibitions share the same
            // layer-four creature cohort. Keep their timestamps independent.
            let shared_action = match origin.fragments {
                // Inheritance can read an individual donor between effects.
                // In that pass retain the ordinary per-recipient grants.
                [
                    StaticAbilityFragment::SubtypeActivation { .. }
                    | StaticAbilityFragment::GraveyardCreatureScavenge(_),
                ] if enabled && !include_inheritance => growth_cost::shared_activation(object.card)
                    .map(|(recipients, ability)| LayerSixAction::SharedActivation {
                        recipients,
                        grant: GrantedAbilityKey {
                            source,
                            kind: GrantedAbilityKind::ActivatedTemplate(ability),
                            granting_card: object.card,
                            grantor_controller: object.controller,
                            timestamp: provider_time(source),
                            fragment: Some((origin.line, 0)),
                        },
                    }),
                [StaticAbilityFragment::OpposingCreatureKeywordProhibition(keywords)] => {
                    Some(LayerSixAction::CreatureKeywords {
                        player: object.controller.other(),
                        cohort: KeywordCohort::Creatures,
                        keywords: *keywords,
                        prohibit: true,
                        exclude: None,
                    })
                }
                fragments => {
                    shared_creature_keywords(fragments).map(|(keywords, other, cohort)| {
                        LayerSixAction::CreatureKeywords {
                            player: object.controller,
                            cohort,
                            keywords,
                            prohibit: false,
                            exclude: other.then_some(id),
                        }
                    })
                }
            };
            let effect = if let Some(action) = shared_action.filter(|_| enabled) {
                let index = effects.len();
                effects.push(LayerSixEffect {
                    provider: Some(id),
                    started_earlier: origin.first_layer < AbilityLayer::Ability,
                    timestamp: provider_time(source),
                    recipients: Vec::new(),
                    action,
                });
                Some(index)
            } else if enabled && (removes || removes_land_nonmana || removes_keywords || provides) {
                let time = provider_time(source);
                let enchanted_player = live_removal
                    .filter(|effect| {
                        !provides
                            && !removes_loyalty_creature
                            && !removes_attachment
                            && effect.recipients
                                == crate::cards::LiveStatRecipients::EnchantedPlayerCreatures
                            && effect.condition.is_none()
                    })
                    .map(|_| object.attached_to_player);
                let recipients: Vec<_> = if enchanted_player.is_some() {
                    Vec::new()
                } else if removes_loyalty_creature {
                    loyalty_creature_recipients
                        .get(u128::from(time))
                        .cloned()
                        .unwrap_or_default()
                } else if let Some(effect) = live_removal.filter(|effect| {
                    matches!(
                        effect.recipients,
                        LiveStatRecipients::Attached | LiveStatRecipients::AttachedOfColor(_)
                    )
                }) {
                    object
                        .attached_to
                        .filter(|recipient| world.live_applies(source, effect, recipient.card))
                        .map(|recipient| vec![recipient.card])
                        .unwrap_or_default()
                } else if let Some(effect) = live_removal {
                    (0..game.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| world.live_applies(source, effect, id))
                        .collect()
                } else if removes_named_lands {
                    named_land_recipients.for_source(world, source)
                } else if removes_attachment || removes_keywords {
                    object
                        .attached_to
                        .filter(|recipient| world.attachment_link(source, *recipient))
                        .map(|recipient| vec![recipient.card])
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                let named_only = removes_named_lands
                    && origin.fragments.iter().all(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::EntryMode(_)
                                | StaticAbilityFragment::BlankOpposingNamedLands
                                | StaticAbilityFragment::TapMana {
                                    recipients: crate::cards::ManaRecipients::OpposingNamedLands,
                                    ..
                                }
                        )
                    });
                // Only a standalone, redundant keyword grant has no other
                // effects to order. Counted instances keep their original rows.
                let counter_grant = match origin.fragments {
                    [StaticAbilityFragment::CounterKeywords(grant)]
                        if grant.kind == Some(CounterKind::PlusOne)
                            && !grant
                                .keywords
                                .intersects(Keywords::DECAYED.union(Keywords::RIOT)) =>
                    {
                        Some(*grant)
                    }
                    _ => None,
                };
                let mut rows = Vec::new();
                if let Some(grants) = grants.filter(|_| counter_grant.is_none()) {
                    // Keep the original fragment numbers and recipient order.
                    // Most groups have no disabled grants and need no table.
                    let mut disabled = None;
                    for (index, fragment) in origin.fragments.iter().enumerate() {
                        if !grant_enabled(world, source, fragment) {
                            disabled.get_or_insert_with(|| {
                                legality_work::table(false, origin.fragments.len())
                            })[index] = true;
                        }
                    }
                    // Use the one possible recipient for local grants. The
                    // fragment still checks the exact attachment generation.
                    let range = match grants {
                        _ if named_only => 0..0,
                        LayerSixRecipients::ControlledCreatureSubtype(_)
                        | LayerSixRecipients::ControlledCreatures
                        | LayerSixRecipients::OpposingCreatures => 0..0,
                        LayerSixRecipients::Source => i..i + 1,
                        LayerSixRecipients::Attached => attachment_recipient(object.attached_to),
                        LayerSixRecipients::General => 0..game.state.objects.len(),
                    };
                    let named: &[CardId] = match grants {
                        _ if named_only => &recipients,
                        LayerSixRecipients::ControlledCreatures => {
                            controlled_creatures[object.controller.index()].rows()
                        }
                        LayerSixRecipients::OpposingCreatures => {
                            controlled_creatures[object.controller.other().index()].rows()
                        }
                        LayerSixRecipients::ControlledCreatureSubtype(subtype) => {
                            subtype_recipients
                                .entry((object.controller.index(), subtype))
                                .or_insert_with(|| {
                                    legality_work::charge(game.state.objects.len());
                                    #[cfg(feature = "test-support")]
                                    {
                                        let (read, found) = CREATURE_GRANT_ROWS.get();
                                        CREATURE_GRANT_ROWS.set((
                                            read.saturating_add(game.state.objects.len()),
                                            found,
                                        ));
                                    }
                                    (0..game.state.objects.len())
                                        .map(|target| target as CardId)
                                        .filter(|&target| {
                                            world.controlled_creature_trigger_applies(
                                                source, target, false, false,
                                            ) && world
                                                .subtypes(target)
                                                .has(world.definition(target), subtype)
                                        })
                                        .collect::<Vec<_>>()
                                })
                        }
                        _ => &[],
                    };
                    #[cfg(feature = "test-support")]
                    if matches!(
                        grants,
                        LayerSixRecipients::ControlledCreatureSubtype(_)
                            | LayerSixRecipients::ControlledCreatures
                            | LayerSixRecipients::OpposingCreatures
                    ) {
                        let (read, found) = CREATURE_GRANT_ROWS.get();
                        CREATURE_GRANT_ROWS.set((read, found.saturating_add(named.len())));
                    }
                    let targets = named
                        .iter()
                        .copied()
                        .chain(range.map(|target| target as CardId));
                    for id in targets {
                        legality_work::charge(1);
                        if removes_named_lands {
                            characteristic_layers::type_reads(1);
                        }
                        let subtypes = std::cell::LazyCell::new(|| world.subtypes(id));
                        for (index, fragment) in origin.fragments.iter().enumerate() {
                            if disabled.as_ref().is_some_and(|flags| flags[index]) {
                                continue;
                            }
                            if let Some(row) = grant_fragment(
                                world,
                                source,
                                fragment,
                                (id, grants),
                                || *subtypes,
                                time,
                                ManaGrantOrigin::Static {
                                    line: origin.line,
                                    fragment: u16::try_from(index)
                                        .capacity("immutable ability fragment"),
                                    timestamp: time,
                                },
                            ) {
                                if let Some((recipient, effect, bonus)) =
                                    acquired_static_effect(world, &row, *fragment)
                                {
                                    if let Some(stats) = bonus {
                                        equipped_bonuses.push((recipient, effects.len(), stats));
                                    }
                                    effects.push(effect);
                                }
                                reads_granted_keywords |=
                                    matches!(row.condition, GrantCondition::Keyword(_));
                                rows.push(row);
                            }
                        }
                    }
                }
                let loyalty_only = removes_loyalty_creature
                    && origin.fragments.iter().all(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::EntryMode(_)
                                | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                        )
                    });
                if (named_only || loyalty_only)
                    && recipients.is_empty()
                    && origin.first_layer < AbilityLayer::Ability
                {
                    None
                } else {
                    let action = if let Some(grant) = counter_grant {
                        LayerSixAction::PlusOneKeywords(grant)
                    } else if let Some(Some(player)) = enchanted_player {
                        LayerSixAction::RemovePlayerCreatures(
                            player,
                            Rc::clone(&controlled_creatures[player.index()]),
                        )
                    } else if removes {
                        if provides {
                            LayerSixAction::RemoveAndGrant(rows)
                        } else {
                            LayerSixAction::Remove
                        }
                    } else if removes_land_nonmana {
                        LayerSixAction::RemoveLandNonmana(Rc::clone(&effective_lands))
                    } else if removes_keywords {
                        LayerSixAction::RemoveKeywordsAndGrant {
                            keywords: removed_keywords,
                            grants: rows,
                        }
                    } else {
                        LayerSixAction::GrantEach(rows)
                    };
                    let index = effects.len();
                    effects.push(LayerSixEffect {
                        provider: Some(id),
                        started_earlier: origin.first_layer < AbilityLayer::Ability,
                        timestamp: time,
                        recipients,
                        action,
                    });
                    Some(index)
                }
            } else {
                None
            };
            groups.push(EvaluatedAbilityGroup {
                source,
                group,
                first_layer: origin.first_layer,
                effect: effect.or(inherited),
                enabled,
            });
        }
    }
    if let Some(state) = world.roles() {
        for row in &state.resolved_ability_modifications {
            if return_ability_modification::active(world, row) {
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: false,
                    timestamp: row.timestamp,
                    recipients: vec![row.recipient.card],
                    action: LayerSixAction::RemoveAndGrant(vec![LayerSixGrant {
                        recipient: row.recipient.card,
                        toxic: 0,
                        condition: GrantCondition::Always,
                        keywords: row.keywords,
                        abilities: Vec::new(),
                        mana: Vec::new(),
                    }]),
                });
            }
        }
        for row in &state.source_linked_effects {
            if !source_linked_effects::active(world, row) {
                continue;
            }
            let action = match row.kind {
                SourceLinkedEffectKind::RemoveAbilities
                | SourceLinkedEffectKind::ControlWithoutAbilitiesOrCombat
                | SourceLinkedEffectKind::RemoveAbilitiesUntilEndOfTurn
                | SourceLinkedEffectKind::RemoveAbilitiesUntilNextTurn => LayerSixAction::Remove,
                kind if kind.grants_treasure_mana() => {
                    let returned = row.kind == SourceLinkedEffectKind::ReturnedTreasure;
                    let grants = vec![LayerSixGrant {
                        recipient: row.recipient.card,
                        toxic: 0,
                        condition: GrantCondition::Always,
                        keywords: Keywords::NONE,
                        abilities: Vec::new(),
                        mana: vec![GrantedManaAbility {
                            source: if kind == SourceLinkedEffectKind::Treasure {
                                row.source
                            } else {
                                row.recipient
                            },
                            production: ManaProduction::any_color(1),
                            sacrifice: true,
                            subtype_derived: false,
                            origin: Some(ManaGrantOrigin::Resolved(row.timestamp)),
                        }],
                    }];
                    if returned {
                        LayerSixAction::GrantEach(grants)
                    } else {
                        LayerSixAction::RemoveAndGrant(grants)
                    }
                }
                SourceLinkedEffectKind::BlankLandWhileBlighted => {
                    LayerSixAction::RemoveAndGrant(vec![LayerSixGrant {
                        recipient: row.recipient.card,
                        toxic: 0,
                        condition: GrantCondition::Always,
                        keywords: Keywords::NONE,
                        abilities: Vec::new(),
                        mana: vec![GrantedManaAbility {
                            source: row.recipient,
                            production: ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
                            sacrifice: false,
                            subtype_derived: false,
                            origin: Some(ManaGrantOrigin::Resolved(row.timestamp)),
                        }],
                    }])
                }
                SourceLinkedEffectKind::GrantTwoColorlessUntilSourceCast
                | SourceLinkedEffectKind::GrantManaChoiceUntilSourceCast { .. }
                | SourceLinkedEffectKind::GrantLandManaUntilCleanup { .. }
                | SourceLinkedEffectKind::LandUntilControllerNextTurn => {
                    LayerSixAction::GrantEach(vec![LayerSixGrant {
                        recipient: row.recipient.card,
                        toxic: 0,
                        condition: GrantCondition::Always,
                        keywords: Keywords::NONE,
                        abilities: Vec::new(),
                        mana: vec![GrantedManaAbility {
                            source: row.source,
                            production: row
                                .kind
                                .land_tap_production()
                                .or_rollback("land mana grant"),
                            sacrifice: false,
                            subtype_derived: false,
                            origin: Some(ManaGrantOrigin::Resolved(row.timestamp)),
                        }],
                    }])
                }
                SourceLinkedEffectKind::GrantKeywordsWhileSourceControlled(keywords) => {
                    LayerSixAction::Grant {
                        keywords,
                        abilities: Vec::new(),
                    }
                }
                SourceLinkedEffectKind::GrantHexproof => LayerSixAction::Grant {
                    keywords: Keywords::HEXPROOF,
                    abilities: Vec::new(),
                },
                _ => continue,
            };
            effects.push(LayerSixEffect {
                provider: None,
                started_earlier: matches!(
                    row.kind,
                    SourceLinkedEffectKind::Treasure
                        | SourceLinkedEffectKind::TreasureForIncarnation
                ),
                timestamp: row.timestamp,
                recipients: vec![row.recipient.card],
                action,
            });
        }
        // A team grant has one resolution timestamp, but the timeline retains
        // a row per incarnation. Order consecutive identical grants together
        // unless a static condition can observe a keyword between recipients.
        // Keep duplicate IDs: some keywords have nonredundant instances.
        let mut previous_grant = None;
        for row in &state.keyword_effects {
            let object = world.object(row.recipient.card);
            if (matches!(object.zone, Zone::Battlefield | Zone::Stack)
                || matches!(row.origin, KeywordEffectOrigin::Counter { .. }))
                && keyword_counters::applies(world, row)
                && world.reference(row.recipient.card) == row.recipient
                && row.expires_turn.is_none_or(|turn| turn == game.state.turn)
            {
                if !reads_granted_keywords
                    && matches!(row.origin, KeywordEffectOrigin::Resolution { .. })
                {
                    let key = (
                        row.timestamp,
                        row.origin,
                        row.keywords,
                        row.rules,
                        row.expires_turn,
                    );
                    if previous_grant.replace(key) == Some(key)
                        && let Some(effect) = effects.last_mut()
                    {
                        effect.recipients.push(row.recipient.card);
                        continue;
                    }
                } else {
                    previous_grant = None;
                }
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: false,
                    timestamp: row.timestamp,
                    recipients: vec![row.recipient.card],
                    action: if let KeywordEffectOrigin::ResolutionToxic { amount, .. } = row.origin
                    {
                        LayerSixAction::GrantEach(vec![LayerSixGrant {
                            recipient: row.recipient.card,
                            toxic: amount,
                            condition: GrantCondition::Always,
                            keywords: Keywords::NONE,
                            abilities: Vec::new(),
                            mana: Vec::new(),
                        }])
                    } else if matches!(
                        row.origin,
                        KeywordEffectOrigin::ResolutionRemoval { .. }
                            | KeywordEffectOrigin::ResolutionRemovalUntilNextTurn { .. }
                    ) {
                        LayerSixAction::RemoveKeywordsAndGrant {
                            keywords: row.keywords,
                            grants: Vec::new(),
                        }
                    } else {
                        LayerSixAction::Grant {
                            keywords: row.keywords,
                            abilities: Vec::new(),
                        }
                    },
                });
            }
        }
    }
    if let Some(state) = world.roles() {
        for row in &state.animations {
            if world.object(row.object.card).zone == Zone::Battlefield
                && world.reference(row.object.card) == row.object
                && row.keywords != Keywords::NONE
            {
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: true,
                    timestamp: row.timestamp,
                    recipients: vec![row.object.card],
                    action: LayerSixAction::Grant {
                        keywords: row.keywords,
                        abilities: Vec::new(),
                    },
                });
            }
        }
    }
    if let Some(grants) = &game.state.temporary_abilities {
        for grant in grants.iter() {
            let object = world.object(grant.recipient.card);
            if object.zone == Zone::Battlefield
                && world.reference(grant.recipient.card) == grant.recipient
                && (grant.permanent || grant.expires_turn == game.state.turn)
            {
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: false,
                    timestamp: grant.timestamp,
                    recipients: vec![grant.recipient.card],
                    action: LayerSixAction::Grant {
                        keywords: Keywords::NONE,
                        abilities: vec![GrantedAbilityKey {
                            source: grant.grantor,
                            granting_card: grant.granting_card,
                            grantor_controller: grant.grantor_controller,
                            kind: GrantedAbilityKind::TriggeredTemplate(grant.ability),
                            timestamp: grant.timestamp,
                            fragment: None,
                        }],
                    },
                });
            }
        }
    }
    if let Some(grants) = &game.state.self_granted_abilities {
        for grant in grants.iter() {
            let recipient = world.object(grant.recipient.card);
            if recipient.zone == Zone::Battlefield
                && world.reference(grant.recipient.card) == grant.recipient
                && grant
                    .expires_turn
                    .is_none_or(|turn| turn == game.state.turn)
                && grant
                    .source_control
                    .is_none_or(|condition| condition.active(world))
            {
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: false,
                    timestamp: grant.timestamp,
                    recipients: vec![grant.recipient.card],
                    action: LayerSixAction::GrantSelf(grant.timestamp),
                });
                if let Some((_, production)) = grant.kind.controlled_tap_mana() {
                    let recipients = (0..game.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| grant.tap_mana_grant(world, id).is_some())
                        .collect();
                    effects.push(LayerSixEffect {
                        provider: None,
                        started_earlier: false,
                        timestamp: grant
                            .effect_timestamp
                            .or_rollback("self-granted static effect"),
                        recipients,
                        action: LayerSixAction::SelfGrantedMana {
                            activation: None,
                            acquisition: grant.timestamp,
                            mana: GrantedManaAbility {
                                source: grant.recipient,
                                production,
                                sacrifice: false,
                                subtype_derived: false,
                                origin: Some(ManaGrantOrigin::Resolved(grant.timestamp)),
                            },
                        },
                    });
                }
                let (recipients, keywords) = match grant.kind {
                    SelfGrantedAbilityKind::OwnTurnFirstStrike
                        if recipient.controller == game.state.active =>
                    {
                        (vec![grant.recipient.card], Keywords::FIRST_STRIKE)
                    }
                    SelfGrantedAbilityKind::OtherControlledCreatureKeywords(keywords) => {
                        let recipients = (0..game.state.objects.len())
                            .map(|id| id as CardId)
                            .filter(|&id| {
                                let target = world.object(id);
                                id != grant.recipient.card
                                    && target.zone == Zone::Battlefield
                                    && target.controller == recipient.controller
                                    && world.kinds(id) & 1 != 0
                            })
                            .collect();
                        (recipients, keywords)
                    }
                    _ => continue,
                };
                effects.push(LayerSixEffect {
                    provider: None,
                    started_earlier: false,
                    timestamp: grant
                        .effect_timestamp
                        .or_rollback("self-granted static effect"),
                    recipients,
                    action: LayerSixAction::SelfGrantedKeywords {
                        source: grant.recipient.card,
                        acquisition: grant.timestamp,
                        keywords,
                    },
                });
            }
        }
    }
    returned_auras::append_effects(world, &mut effects);
    let result = apply_layer_six(world, objects, &effects);
    // Repeated power and toughness queries see the same enabled effects.
    // Sum each active Equipment bonus once in the original order.
    let mut bonuses = Vec::new();
    for (recipient, effect, stats) in equipped_bonuses {
        if result.started[effect] {
            legality_work::grow_with(&mut bonuses, recipient as usize + 1, Stats::default);
            bonuses[recipient as usize] += stats;
        }
    }
    let mut active_self_grants = linear::IdSet::default();
    if effects
        .iter()
        .any(|e| matches!(e.action, LayerSixAction::GrantSelf(_)))
    {
        for (i, object) in result.objects.iter().enumerate() {
            for &time in &object.self_grants {
                active_self_grants.insert(AbilityEvaluation::acquisition_key(i as CardId, time));
            }
        }
    }
    let lands_lose_nonmana_abilities =
        effects
            .iter()
            .zip(result.started.iter())
            .any(|(effect, &started)| {
                started && matches!(effect.action, LayerSixAction::RemoveLandNonmana(_))
            });
    let mut evaluation = AbilityEvaluation {
        lands_lose_nonmana_abilities,
        active_self_grants,
        nonmana_self_activations: OnceCell::new(),
        shared_borrowed: OnceCell::new(),
        result,
        groups: groups.into(),
        first_group: first_group.into(),
        equipped_bonuses: bonuses.into(),
    };
    apply_rule_effects(world, &mut evaluation);
    evaluation
}

/// CR613.11: external blocking restrictions affect rules, not abilities. They
/// apply after characteristic layers and cannot be erased from the recipient.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_rule_effects<W: CharacteristicWorld + ?Sized>(
    world: &W,
    evaluation: &mut AbilityEvaluation,
) {
    let game = world.game();
    for (i, _) in game.state.objects.iter().enumerate() {
        let source = i as CardId;
        let object = world.object(source);
        if object.zone != Zone::Battlefield {
            continue;
        }
        let reference = world.reference(source);
        for (group, origin) in object.card.static_ability_groups().iter().enumerate() {
            if !evaluation.group_available(reference, group) {
                continue;
            }
            for (fragment_index, fragment) in origin.fragments.iter().enumerate() {
                if !matches!(
                    fragment,
                    StaticAbilityFragment::AttachmentRule(..)
                        | StaticAbilityFragment::StaticRuleGrant(..)
                        | StaticAbilityFragment::CounterRule(..)
                ) {
                    continue;
                }
                if !grant_enabled(world, reference, fragment) {
                    continue;
                }
                let recipients = match fragment {
                    StaticAbilityFragment::StaticRuleGrant(grant) if grant.source_only() => {
                        i..i + 1
                    }
                    StaticAbilityFragment::AttachmentRule(_) => {
                        attachment_recipient(object.attached_to)
                    }
                    _ => 0..game.state.objects.len(),
                };
                for recipient in recipients {
                    legality_work::charge(1);
                    if let Some(row) = grant_fragment(
                        world,
                        reference,
                        fragment,
                        (recipient as CardId, LayerSixRecipients::General),
                        || world.subtypes(recipient as CardId),
                        0,
                        ManaGrantOrigin::Static {
                            line: origin.line,
                            fragment: u16::try_from(fragment_index)
                                .capacity("immutable ability fragment"),
                            timestamp: 0,
                        },
                    ) {
                        evaluation.result.objects[recipient].keywords = evaluation.result.objects
                            [recipient]
                            .keywords
                            .union(row.keywords);
                    }
                }
            }
        }
    }
    if let Some(state) = world.roles() {
        for row in &state.keyword_effects {
            if matches!(
                world.object(row.recipient.card).zone,
                Zone::Battlefield | Zone::Stack
            ) && world.reference(row.recipient.card) == row.recipient
                && row.expires_turn.is_none_or(|turn| turn == game.state.turn)
            {
                let object = &mut evaluation.result.objects[row.recipient.card as usize];
                object.keywords = object.keywords.union(row.rules);
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GrantedStaticRule {
    Intimidate,
    PlaneswalkerAttackLimit,
    EquippedCreatureDeathMultiplier,
    EquippedCreatureBonus,
    UntappedSelfKeywords(Keywords),
    LookAtLibraryTop,
    TargetTax(u32),
    ProtectionFromSubtype(&'static str),
    ProtectionFromCreatureSubtype(&'static str),
    ProtectionFrom(crate::cards::ProtectionQuality),
    ProtectionFromEachColorPreservingAuras,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GrantedAbilityView {
    pub grantor: ObjectRef,
    pub granting_card: Card,
    /// Words frozen when the ability was created, independent of any
    /// temporary changes to the present grantor or recipient.
    #[serde(skip_serializing_if = "TextChanges::is_empty")]
    pub created_with_words: TextChanges,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_rule: Option<GrantedStaticRule>,
    /// An active self-death trigger granted by a conditional static ability.
    #[serde(skip_serializing_if = "is_false")]
    pub conditional_self_death: bool,
    pub grantor_controller: Player,
    pub timestamp: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AbilityAvailabilityView {
    pub printed: bool,
    #[serde(skip)]
    pub(crate) printed_keywords: Keywords,
    pub grants: Vec<GrantedAbilityView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn evaluated_abilities(&self) -> Option<Rc<AbilityEvaluation>> {
        evaluate_if_needed(self)
    }
    pub(super) fn printed_abilities_available(&self, id: CardId) -> bool {
        CharacteristicWorld::printed_abilities_available(self, id)
    }
    pub(super) fn continuous_fragment_available(
        &self,
        source: CardId,
        matches: impl Fn(&StaticAbilityFragment) -> bool,
    ) -> bool {
        self.characteristic_query()
            .continuous_fragment_available(source, matches)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectView {
    pub(super) fn printed_abilities_available(&self) -> bool {
        self.zone != Zone::PhasedOut && self.abilities.as_ref().is_none_or(|value| value.printed)
    }
    #[cfg(feature = "test-support")]
    pub(super) fn static_grant_available(
        &self,
        grantor: ObjectRef,
        granting_card: Card,
        rule: GrantedStaticRule,
    ) -> bool {
        self.abilities.as_ref().is_some_and(|value| {
            legality_work::rows(&value.grants).iter().any(|grant| {
                grant.grantor == grantor
                    && grant.granting_card == granting_card
                    && grant.static_rule == Some(rule)
            })
        })
    }
    pub(super) fn grant_available(
        &self,
        grantor: ObjectRef,
        granting_card: Card,
        ability: u16,
        timestamp: Option<u64>,
    ) -> bool {
        self.grant_available_at(grantor, granting_card, ability, timestamp, None)
    }

    /// A slot is valid only within this frozen view. Check the full grant
    /// identity there and never fall back to a different surviving instance.
    pub(super) fn grant_available_at(
        &self,
        grantor: ObjectRef,
        granting_card: Card,
        ability: u16,
        timestamp: Option<u64>,
        slot: Option<usize>,
    ) -> bool {
        let matches = |grant: &GrantedAbilityView| {
            grant.grantor == grantor
                && grant.granting_card == granting_card
                && grant.ability == Some(ability)
                && grant.static_rule.is_none()
                && timestamp.is_none_or(|time| grant.timestamp == time)
        };
        let Some(value) = self.abilities.as_ref() else {
            return slot.is_none();
        };
        if let Some(slot) = slot {
            legality_work::charge(1);
            value.grants.get(slot).is_some_and(matches)
        } else {
            legality_work::rows(&value.grants).iter().any(matches)
        }
    }
}
