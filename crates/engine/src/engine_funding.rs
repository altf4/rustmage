//! Exact reachability for mana sources. Pure production uses compact cost worlds.
use super::*;
use crate::cards::{ManaFollowup, ReplacementFilter, StaticAbilityFragment};
use ability_world::CharacteristicWorld;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
#[doc(hidden)]
#[path = "engine_funding_planner.rs"]
pub mod planner;
#[path = "engine_funding_tap_trace.rs"]
mod tap_trace;
use planner::linked_planner;
pub(super) use tap_trace::TapTrace;
#[doc(hidden)]
#[path = "engine_cast_cost_planning.rs"]
pub mod cast_cost_planning;
#[path = "engine_funding_damage.rs"]
mod funding_damage;
use cast_cost_planning::CostContext;
#[doc(hidden)]
#[path = "engine_funding_entries.rs"]
pub mod funding_entries;
use funding_entries::{EntryProjection, PaymentContinuation};
#[doc(hidden)]
#[path = "engine_funding_entry_devour.rs"]
mod entry_devour_projection;
#[doc(hidden)]
#[path = "engine_funding_entry_exiles.rs"]
pub mod funding_entry_exiles;
#[doc(hidden)]
#[path = "engine_funding_linked_copies.rs"]
pub mod funding_linked_copies;

type FundingManaActivation = (
    u16,
    &'static ActivatedAbility,
    Option<BorrowedDescriptor>,
    Option<(Card, u64)>,
    Option<ability_order::GrantedAbilityKey>,
);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct FundingGoal {
    pub actor: Player,
    pub required: Mana,
    pub generic: u32,
    pub reserve: Option<(ObjectRef, AdditionalCost)>,
    pub source: Option<(
        ObjectRef,
        u16,
        Counters,
        Card,
        Option<u64>,
        ActivationCostRoute,
    )>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingGoal {
    pub(super) fn snow_cost(&self) -> u32 {
        self.source
            .as_ref()
            .map_or(0, |(_, index, _, definition, _, route)| {
                if route.replaces_printed_cost() {
                    0
                } else {
                    definition.activation_snow_cost(*index)
                }
            })
    }

    /// CR601.2g opens a window for the locked total, not the printed cost.
    /// Paying {0} still needs acknowledgment, but requires no mana.
    fn requires_mana(&self) -> bool {
        self.generic != 0 || self.required.iter().any(|&amount| amount != 0)
    }

    fn mana_total(&self) -> u128 {
        u128::from(self.generic) + self.required.into_iter().map(u128::from).sum::<u128>()
    }

    fn activation_life_cost_kind(&self) -> life_loss::CostKind {
        self.source.as_ref().map_or(
            life_loss::CostKind::Other,
            |(_, index, _, definition, ..)| {
                life_loss::CostKind::activation(definition.activation(*index))
            },
        )
    }

    fn life_cost_kind(&self, purpose: mana_lots::Purpose) -> life_loss::CostKind {
        if matches!(purpose, mana_lots::Purpose::Spell(_)) {
            life_loss::CostKind::SpellOrNonmanaActivation
        } else {
            self.activation_life_cost_kind()
        }
    }

    fn activation_life_payable<W: CharacteristicWorld + ?Sized>(&self, world: &W) -> bool {
        self.source
            .as_ref()
            .is_none_or(|(_, index, _, definition, _, route)| {
                life_loss::activation_payment_allowed(
                    world,
                    definition.activation(*index),
                    *route,
                    world.game().mana_activation_life_increase_for_goal(self),
                )
            })
    }

    /// Source identity and control are reserved; permission is read when paying.
    fn source_sacrifice_payable<W: CharacteristicWorld + ?Sized>(&self, world: &W) -> bool {
        self.source
            .as_ref()
            .is_none_or(|(source, index, _, definition, ..)| {
                !definition.activation(*index).cost.sacrifice
                    || !world.sacrifice_payment_prohibited(source.card)
            })
    }

    fn reserved_sacrifice_payable<W: CharacteristicWorld + ?Sized>(&self, world: &W) -> bool {
        self.reserve.is_none_or(|(reference, spec)| {
            !spec
                .in_zone(world.object(reference.card).zone)
                .kind
                .sacrifices_permanent_as_cost()
                || !world.sacrifice_payment_prohibited(reference.card)
        })
    }

    fn reserves_source_tap(&self, object: ObjectRef) -> bool {
        self.source
            .as_ref()
            .is_some_and(|(source, ability, _, definition, ..)| {
                *source == object && definition.activation(*ability).cost.tap
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
struct Resource {
    id: CardId,
    attacking: bool,
    object: Object,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct PaymentDeparture {
    object: ObjectRef,
    source: mana_lots::Source,
    power: i128,
    counters: Option<Rc<Counters>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn activation_counter_placement_payable<W: CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
) -> bool {
    goal.source
        .as_ref()
        .is_none_or(|(source, index, _, definition, ..)| {
            !activations::mana_loyalty_placement_prohibited(
                world,
                *source,
                definition.activation(*index),
            ) && !activations::printed_counter_placement_prohibited(
                world,
                *source,
                *definition,
                *index,
            )
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct FundingState<'g> {
    prospective_entrant: Option<CardId>,
    game: &'g Game,
    actor: Player,
    life_gained: [u128; 2],
    life_lost: [u128; 2],
    damage_history: Option<Rc<funding_damage::DamageHistory>>,
    enduring_story: [bool; 2],
    exhaust_activated: [bool; 2],
    artifact_activated: [bool; 2],
    permanent_left_battlefield: [bool; 2],
    void_active_this_turn: bool,
    day_night: Option<crate::cards::DayNight>,
    active: Player,
    mana: [u128; 6],
    lots: Vec<mana_lots::Lot>,
    // Strict spell-only mana cannot pay any intermediate activated ability.
    // This fixed query bound includes all frozen ancestor payments and limits
    // only equivalent search-key amounts, never owned pools or allocations.
    spell_lot_demand: Option<u128>,
    purpose: mana_lots::Purpose,
    payment_source: Option<ObjectRef>,
    payment_mana_life_increase: u64,
    exhaust_source_reuse_authorized: bool,
    source_use_independent: bool,
    required_face_up: Option<ObjectRef>,
    pub(super) contributors: Option<Box<crew::ContributorSelection>>,
    // Sparse last-known facts for exact enclosing sources that leave a speculative world.
    payment_departures: Vec<PaymentDeparture>,
    watched_sources: Vec<ObjectRef>,
    life: i128,
    other_life: i128,
    life_replacement_possible: bool,
    inheritance_possible: bool,
    hidden_library_tops: u8,
    resources: Vec<Resource>,
    named_counters: live_counters::Rows,
    copy_recipes: copies::Rows,
    counter_placement_history: counter_placement_history::Rows,
    convoke: bool,
    activation_tap_payment: Option<waterbend::TapPayment>,
    power_sensitive: bool,
    creatures_died: u64,
    nontoken_creatures_died: u64,
    non_zombie_creature_died: bool,
    controlled_creatures_died: [u64; 2],
    graveyard_left: [u64; 2],
    food_sacrificed: [bool; 2],
    pub(super) zone_change_turn_history: turn_facts::ZoneChangeTurnHistory,
    plus_one_counter_recipients: [bool; 2],
    sacrifice_group: Vec<ObjectRef>,
    cost_group: Option<(AdditionalCost, Vec<ObjectRef>)>,
    cast_costs: Option<Box<CostContext>>,
    entry_projection: Option<Box<EntryProjection>>,
    continuation: Option<Box<PaymentContinuation<'g>>>,
    /// One boolean query owns this cache; action enumeration worlds never do.
    continuation_memo: Option<Rc<ContinuationMemo>>,
    /// A projected completion removes only its resolved child from CR605.3c's
    /// active-instance chain; the real game's immutable active frames stay intact.
    active_mana_keys: Option<Vec<mana_announcements::ManaActivationKey>>,
    borrowed_uses: Vec<(ObjectRef, u64)>,
    self_grant_uses: Vec<(ObjectRef, u64)>,
    graveyard_borrowing: graveyard_borrowing::Rows,
    borrowed_slots: borrowed_activations::SlotRows,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ability_world::CharacteristicWorld for FundingState<'_> {
    fn prospective_entrant(&self) -> Option<CardId> {
        self.prospective_entrant
    }
    fn library_top_hidden_by_payment(&self, owner: Player) -> bool {
        self.hidden_library_tops & (1 << owner.index()) != 0
    }

    fn projected_craft_materials(&self, source: ObjectRef) -> &[ObjectRef] {
        self.entry_projection.as_ref().map_or(&[], |projection| {
            projection
                .craft_materials
                .iter()
                .find_map(|(object, materials)| (*object == source).then_some(materials.as_slice()))
                .unwrap_or_default()
        })
    }
    fn void_active_this_turn(&self) -> bool {
        self.void_active_this_turn
    }
    fn departed_source_power(&self, source: ObjectRef) -> Option<i128> {
        self.payment_departures
            .iter()
            .find(|departure| departure.object == source)
            .map(|departure| departure.power)
            .or_else(|| self.game.contributor_source_facts(source).map(|f| f.power))
    }
    fn departed_source_counter_count(&self, source: ObjectRef, kind: CounterKind) -> Option<u64> {
        self.payment_departures
            .iter()
            .find(|departure| departure.object == source)
            .map(|departure| {
                departure
                    .counters
                    .as_ref()
                    .map_or(0, |counters| counters.get(kind))
            })
    }
    fn departed_source_subtypes(&self, source: ObjectRef) -> Option<(Card, GrantedSubtypes)> {
        self.payment_departures
            .iter()
            .find(|departure| departure.object == source)
            .map(|departure| (departure.source.card, departure.source.subtypes))
            .or_else(|| {
                self.game
                    .contributor_source_facts(source)
                    .map(|facts| (facts.card, facts.granted_subtypes))
            })
    }
    fn projected_self_grant_used(&self, source: ObjectRef, timestamp: u64) -> bool {
        self.self_grant_uses.contains(&(source, timestamp))
    }
    fn borrowed_slots_state(&self) -> &borrowed_activations::SlotRows {
        &self.borrowed_slots
    }
    fn borrowed_slots(&self) -> &[borrowed_activations::SlotRow] {
        self.borrowed_slots
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn graveyard_borrowing_state(&self) -> &graveyard_borrowing::Rows {
        &self.graveyard_borrowing
    }
    fn graveyard_borrowing(&self) -> &[graveyard_borrowing::Row] {
        self.graveyard_borrowing
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn artifact_activated_this_turn(&self, player: Player) -> bool {
        self.artifact_activated[player.index()]
    }
    fn exhaust_activated_this_turn(&self, player: Player) -> bool {
        self.exhaust_activated[player.index()]
    }
    fn has_enduring_story(&self, player: Player) -> bool {
        self.enduring_story[player.index()]
    }
    fn ability_origin(&self, id: CardId) -> Option<u64> {
        if self.object(id).zone != Zone::Battlefield {
            return None;
        }
        let object = self.reference(id);
        self.entry_projection
            .as_ref()
            .and_then(|p| p.copy_origins.iter().find(|(source, _)| *source == object))
            .map_or_else(
                || self.game.copy_ability_origin(object),
                |(_, origin)| *origin,
            )
    }
    fn provided_origin(&self, object: ObjectRef) -> Option<u64> {
        self.entry_projection
            .as_ref()
            .and_then(|p| {
                p.provided_origins
                    .iter()
                    .find(|(source, _)| *source == object)
            })
            .map_or_else(
                || self.game.copied_grant_origin(object),
                |(_, origin)| *origin,
            )
    }
    fn face_down(&self, id: CardId) -> bool {
        self.projected_face_down_physical(self.reference(id))
            .is_some()
    }
    fn temporary_copy_rows_state(&self) -> &temporary_copy::Rows {
        self.entry_projection
            .as_ref()
            .map_or(&self.game.state.temporary_copies, |p| &p.temporary_copies)
    }
    fn temporary_copy_view(&self, object: ObjectRef) -> Option<TemporaryCopyView> {
        let mut view = self
            .temporary_copy_rows_state()
            .as_ref()?
            .iter()
            .find(|row| row.object == object)?
            .view();
        view.layers.retain(|layer| {
            layer
                .deadline
                .source_applies(object, |id| self.object(id), self.roles())
        });
        view.active_origin = view.layers.last()?.origin;
        Some(view)
    }
    fn stored_recipe(&self, id: CardId) -> Option<CopyRecipe> {
        let reference = self.reference(id);
        let rows = self.copy_recipes.as_ref()?;
        let index = rows.binary_search_by_key(&id, |row| row.object.card).ok()?;
        (rows[index].object == reference).then_some(rows[index].recipe)
    }
    fn copy_rows_state(&self) -> &copies::Rows {
        &self.copy_recipes
    }
    fn static_sources(&self) -> &[CardId] {
        self.entry_projection
            .as_ref()
            .map_or(&self.game.state.static_sources, |p| &p.static_sources)
    }
    fn trigger_multiplier_sources(&self) -> &[CardId] {
        self.entry_projection.as_ref().map_or_else(
            || self.game.trigger_multiplier_sources(),
            |projection| projection.static_sources.as_slice(),
        )
    }
    fn attachment_sources(&self) -> &[CardId] {
        self.entry_projection
            .as_ref()
            .map_or(&self.game.state.attachment_sources, |p| {
                &p.attachment_sources
            })
    }
    fn roles(&self) -> Option<&roles::RoleState> {
        self.entry_projection
            .as_ref()
            .map(|p| &p.roles)
            .or(self.game.state.roles.as_deref())
    }
    fn entry_values(&self) -> &[entry_choices::ChoiceRow] {
        self.entry_projection.as_ref().map_or_else(
            || {
                self.game
                    .state
                    .entry_values
                    .as_deref()
                    .map_or(&[] as &[entry_choices::ChoiceRow], |rows| rows.as_slice())
            },
            |p| p.entry_values.as_slice(),
        )
    }
    fn controls(&self) -> Option<&continuous_control::ControlState> {
        self.entry_projection
            .as_ref()
            .map(|p| &p.controls)
            .or(self.game.state.controls.as_deref())
    }
    fn creatures_died(&self) -> u64 {
        self.creatures_died
    }
    fn nontoken_creatures_died(&self) -> u64 {
        self.nontoken_creatures_died
    }
    fn non_zombie_creature_died(&self) -> bool {
        self.non_zombie_creature_died
    }
    fn controlled_creatures_died(&self, player: Player) -> u64 {
        self.controlled_creatures_died[player.index()]
    }
    fn graveyard_departure_count(&self, player: Player) -> u64 {
        self.graveyard_left[player.index()]
    }
    fn food_sacrificed(&self, player: Player) -> bool {
        self.food_sacrificed[player.index()]
    }
    fn zone_change_turn_history(&self) -> turn_facts::ZoneChangeTurnHistory {
        self.zone_change_turn_history.clone()
    }
    fn borrowed_activation_used(&self, source: ObjectRef, slot: u64) -> bool {
        self.borrowed_uses.contains(&(source, slot))
    }
    fn entry_controller_this_turn(&self, source: ObjectRef) -> Option<Player> {
        self.game.entry_controller_this_turn(source).or_else(|| {
            self.entry_projection
                .as_ref()?
                .entered
                .iter()
                .find(|entry| entry.object == source)
                .map(|entry| entry.controller)
        })
    }
    fn another_permanent_of_subtype_entered(
        &self,
        player: Player,
        source: ObjectRef,
        subtype: &str,
    ) -> bool {
        self.game
            .another_permanent_of_subtype_entered(player, source, subtype)
            || self.entry_projection.as_ref().is_some_and(|projection| {
                projection.entered.iter().any(|entry| {
                    entry.controller == player
                        && entry.object != source
                        && entry.creature_types.contains(subtype)
                })
            })
    }
    fn lands_entered_this_turn(&self, player: Player) -> u64 {
        self.entry_projection.as_ref().map_or(
            self.game.state.players[player.index()].lands_entered_this_turn,
            |projection| projection.lands_entered[player.index()],
        )
    }
    fn battle_protector(&self, object: ObjectRef) -> Option<Player> {
        self.entry_projection
            .as_ref()
            .and_then(|p| {
                p.battle_protectors
                    .iter()
                    .find(|(reference, _)| *reference == object)
                    .map(|(_, player)| *player)
            })
            .or_else(|| self.game.battle_protector(object))
    }
    fn day_night(&self) -> Option<crate::cards::DayNight> {
        self.day_night
    }
    fn game(&self) -> &Game {
        self.game
    }
    fn object(&self, id: CardId) -> &Object {
        self.resources
            .iter()
            .find(|resource| resource.id == id)
            .map_or(&self.game.state.objects[id as usize], |resource| {
                &resource.object
            })
    }
    fn counter_placements_this_turn(&self) -> &counter_placement_history::Rows {
        &self.counter_placement_history
    }
    fn named_counter_rows(&self) -> &[live_counters::NamedCounterRow] {
        self.named_counters
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        live_counters::amounts(
            &self.named_counters,
            self.reference(id),
            self.object(id).counters,
        )
    }
    fn unspent_mana(&self, player: Player) -> u128 {
        if player == self.actor {
            self.mana.into_iter().fold(0, u128::saturating_add)
        } else {
            CharacteristicWorld::unspent_mana(self.game, player)
        }
    }
    fn life(&self, player: Player) -> i128 {
        if player == self.actor {
            self.life
        } else {
            self.other_life
        }
    }
    fn damage_turn(&self, player: Player) -> turn_facts::PlayerDamageTurn<'_> {
        self.damage_history.as_ref().map_or_else(
            || self.game.damage_turn_facts(player),
            |history| history.player(player),
        )
    }
    fn life_gained_amount(&self, player: Player) -> u128 {
        self.life_gained[player.index()]
    }
    fn life_lost_amount(&self, player: Player) -> u128 {
        self.life_lost[player.index()]
    }
    fn attacking(&self, id: CardId) -> bool {
        self.resources
            .iter()
            .find(|resource| resource.id == id)
            .map_or_else(
                || self.game.state.attackers.iter().any(|row| row.card == id),
                |resource| resource.attacking && resource.object.zone == Zone::Battlefield,
            )
    }
}

/// Permanent/card witnesses for a projected mana activation cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
struct ExternalManaCost {
    selection: additional_costs::ManaCostObjects,
    kind: EffectChoiceKind,
    // Evidence may start with only a prefix. Keep its remaining choices lazy.
    exact: bool,
}
impl ExternalManaCost {
    fn evidence(threshold: u64, prefix: &[ObjectRef], exact: bool) -> Self {
        Self {
            selection: additional_costs::ManaCostObjects::from_slice(prefix),
            kind: EffectChoiceKind::CollectEvidence(threshold),
            exact,
        }
    }

    fn payment_spec(&self, printed: AdditionalCost) -> Option<AdditionalCost> {
        if printed.kind != EffectChoiceKind::Forage {
            return (self.kind == printed.kind).then_some(printed);
        }
        ForageRoute::MANA_COST_ROUTES
            .into_iter()
            .filter_map(ForageRoute::mana_cost)
            .find_map(|(spec, count)| {
                (spec.kind == self.kind && self.selection.objects().len() == count).then_some(spec)
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub struct FundingMove {
    resource: usize,
    ability: Option<u16>,
    mana_activation_life_increase: u64,
    grantor: Option<ObjectRef>,
    borrowed: Option<BorrowedDescriptor>,
    self_grant: Option<(Card, u64)>,
    payment: [u64; 6],
    counters: Counters,
    production: Mana,
    quality: Option<mana_lots::Quality>,
    allocation: Vec<[u64; 6]>,
    external: Option<ExternalManaCost>,
    /// Facts retained while the funds for an already-announced activation are obtained.
    frozen: Option<Box<FrozenFundingActivation>>,
    output: Option<Box<mana_output::ManaOutput>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct FrozenFundingActivation {
    definition: Card,
    borrowed_slot: Option<u64>,
    began_as_artifact: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingMove {
    fn deferred_cost(&self) -> Option<ManaCost> {
        self.output.as_ref().and_then(|o| o.deferred_cost)
    }

    fn has_pending_cost(&self) -> bool {
        self.external.is_some() || self.deferred_cost().is_some()
    }

    fn template_grant(&self) -> Option<ObjectRef> {
        let grantor = self.grantor?;
        let ability = self.ability?;
        let definition = self.frozen.as_deref()?.definition;
        definition
            .granted_mana_template(Some(ability))
            .then_some(grantor)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Hash, PartialEq, Eq)]
struct ResourceKey {
    definition: usize,
    token: bool,
    card: bool,
    kinds: u16,
    colors: u8,
    protected: bool,
    reserved: bool,
    zone: u8,
    tapped: bool,
    sick: bool,
    entered: bool,
    counters: InitialCounters,
    used: u64,
    loyalty_usage: LoyaltyUsage,
    dealt_damage_this_incarnation: bool,
    dealt_combat_damage_this_incarnation: bool,
    gained: Keywords,
    owned: bool,
    controlled: bool,
    attacking: bool,
    identity: Option<(CardId, u64)>,
    attached: Option<(CardId, u64)>,
    attached_player: Option<Player>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Hash, PartialEq, Eq)]
struct EntryFundingKey {
    rng: u64,
    next_enchantment_creature_entry_counters: [u64; 2],
    remaining_damage_shields: Vec<u64>,
    copy_origins: Vec<(ObjectRef, Option<u64>)>,
    manifested: Vec<(ObjectRef, Card)>,
    order: Vec<ObjectRef>,
    entered: Vec<(ObjectRef, usize)>,
    craft_materials: Vec<(ObjectRef, Vec<ObjectRef>)>,
    lands_entered: [u64; 2],
    battle_protectors: Vec<(ObjectRef, usize)>,
    values: Vec<(ObjectRef, EntryChoiceValue)>,
    riot_haste: Vec<(ObjectRef, u64)>,
    consumed: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Hash, PartialEq, Eq)]
struct FundingKey {
    mana_window_open: bool,
    life_gained: [u128; 2],
    life_lost: [u128; 2],
    damage_history: Option<Rc<funding_damage::DamageHistory>>,
    enduring_story: [bool; 2],
    exhaust_activated: [bool; 2],
    artifact_activated: [bool; 2],
    permanent_left_battlefield: [bool; 2],
    void_active_this_turn: bool,
    day_night: Option<crate::cards::DayNight>,
    payment_departures: Vec<PaymentDeparture>,
    source_linked_effects: Vec<SourceLinkedEffectView>,
    resolved_ability_modifications: Vec<ResolvedAbilityModificationView>,
    entries: Option<EntryFundingKey>,
    histories: Option<(u64, i128)>,
    nontoken_creature_deaths: u64,
    graveyard_left: [u64; 2],
    food_sacrificed: [bool; 2],
    zone_change_turn_history: turn_facts::ZoneChangeTurnHistory,
    plus_one_counter_recipients: [bool; 2],
    controlled_creature_deaths: [u64; 2],
    non_zombie_creature_died: bool,
    borrowed_uses: Vec<(ObjectRef, u64)>,
    self_grant_uses: Vec<(ObjectRef, u64)>,
    graveyard_borrowing: Vec<graveyard_borrowing::Row>,
    borrowed_slots: Vec<borrowed_activations::SlotRow>,
    basic_land_types: Vec<subtypes::BasicLandTypesEffectView>,
    mana: [u128; 6],
    lots: Vec<mana_lots::Lot>,
    life: i128,
    payment_libraries: Option<[Vec<ObjectRef>; 2]>,
    hidden_library_tops: u8,
    // Equivalent sources are interchangeable for feasibility. Protect the
    // enclosing ability's source separately, even if its printed card matches.
    resources: Vec<ResourceKey>,
    named_counters: live_counters::Rows,
    counter_placement_history: counter_placement_history::Rows,
    keyword_counter_timestamps: Vec<(ObjectRef, CounterKind, u64)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct ContinuationMemo {
    visited: RefCell<HashSet<(usize, FundingKey)>>,
    exact: HashSet<CardId>,
    contributors: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[inline]
pub fn payable<N: Copy + Into<u128>>(pool: [N; 6], required: Mana, generic: u64) -> bool {
    let pool = pool.map(Into::into);
    if (0..6).any(|i| pool[i] < u128::from(required[i])) {
        return false;
    }
    let mut left = u128::from(generic);
    for i in 0..6 {
        let spare = pool[i] - u128::from(required[i]);
        if spare >= left {
            return true;
        }
        left -= spare;
    }
    left == 0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn snow_supply(
    pool: [u128; 6],
    fixed: Mana,
    lots: &[mana_lots::Lot],
    purpose: mana_lots::Purpose,
) -> u128 {
    mana_lots::available_snow(lots, purpose)
        .into_iter()
        .zip(pool)
        .zip(fixed)
        .map(|((snow, total), fixed)| snow.min(total.saturating_sub(u128::from(fixed))))
        .sum::<u128>()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn snow_payable(
    pool: [u128; 6],
    fixed: Mana,
    generic: u64,
    snow: u32,
    lots: &[mana_lots::Lot],
    purpose: mana_lots::Purpose,
) -> bool {
    snow == 0
        || (u64::from(snow) <= generic
            && snow_supply(pool, fixed, lots, purpose) >= u128::from(snow))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn snow_allocation_valid(
    domain: ManaPaymentDomain,
    payment: Mana,
    lots: &[mana_lots::Lot],
    allocations: &[[u64; 6]],
) -> bool {
    let mut paid_snow = [0u64; 6];
    for (_, paid) in lots
        .iter()
        .zip(allocations)
        .filter(|(lot, _)| lot.quality.snow_source)
    {
        for (total, amount) in paid_snow.iter_mut().zip(paid) {
            *total += amount;
        }
    }
    domain.snow.is_none_or(|snow| {
        paid_snow
            .into_iter()
            .zip(payment)
            .zip(domain.required)
            .map(|((snow, paid), fixed)| snow.min(u64::from(paid - fixed)))
            .sum::<u64>()
            >= u64::from(snow.required)
    }) && (domain.snow_as_any_color.is_none()
        || cast_payments::snow_colors_payable(
            payment.map(u128::from),
            paid_snow.map(u128::from),
            domain.required,
        ))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn mana_requirements_payable<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
    pool: [u128; 6],
    lots: &[mana_lots::Lot],
    adjusted: cast_origins::PaymentRequirements,
    symbols: (Mana, u32),
) -> bool {
    let cast_origins::PaymentRequirements { required, generic } = adjusted;
    if let Some(supply) = payment_symbols::Supply::eligible(pool, lots, purpose) {
        return supply.payable(
            payment_symbols::Cost::adjusted(
                symbols.0,
                adjusted,
                symbols.1,
                required[..5] != [0; 5]
                    && cast_origins::spends_snow_as_any_color(world, player, purpose),
            ),
            None,
        );
    }
    if required[..5] != [0; 5] && cast_origins::spends_snow_as_any_color(world, player, purpose) {
        let eligible = mana_lots::available_snow(lots, purpose);
        return pool.into_iter().fold(0u128, u128::saturating_add)
            >= required.into_iter().map(u128::from).sum::<u128>() + u128::from(generic)
            && cast_payments::snow_colors_payable(pool, eligible, required);
    }
    payable(pool, required, generic)
}
// Funding is counterfactual. Its pools can exceed the concrete mana storage
// bound without overflowing an observation or excluding a mathematically legal plan.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn funding_payments(pool: [u128; 6], colored: Mana, generic: u64, mut emit: impl FnMut([u64; 6])) {
    visit_funding_payments(pool, colored, generic, |payment| {
        emit(payment);
        false
    });
}

/// Enumerate in the same order as `funding_payments`, stopping when accepted.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn visit_funding_payments(
    pool: [u128; 6],
    colored: Mana,
    generic: u64,
    mut emit: impl FnMut([u64; 6]) -> bool,
) -> bool {
    if auto_tap::limits::active() && generic != 0 {
        // There is at most one split if there is no surplus or if only
        // one component can cover the generic part.
        let spare =
            std::array::from_fn::<_, 6, _>(|i| pool[i].saturating_sub(u128::from(colored[i])));
        if spare.into_iter().filter(|&n| n != 0).count() > 1
            && spare.into_iter().fold(0u128, u128::saturating_add) > u128::from(generic)
        {
            auto_tap::limits::hand_off();
        }
    }
    (linked_planner().visit_payments)(pool, colored, generic, &mut emit)
}
/// Exact equivalents of one mana ability, with duplicate physical allocations removed.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(
    clippy::too_many_arguments,
    reason = "Funding enumerates separate cost modifiers and defers payment checks to the consuming world"
)]
fn funding_cost_payments(
    pool: [u128; 6],
    lots: &[mana_lots::Lot],
    purpose: mana_lots::Purpose,
    cost: ActivationCost,
    discounts: power_up::ActivationDiscounts,
    increase: u32,
    snow: u32,
    reductions: Option<&power_up::ActivationCostReductions>,
    wait_for_sacrifice: bool,
    payment_cost: impl Fn(ManaCost) -> cast_origins::PaymentRequirements,
    mut emit: impl FnMut([u64; 6], Option<ManaCost>, Option<payment_symbols::Cost>),
) {
    let supply = payment_symbols::Supply::eligible(pool, lots, purpose);
    let collect_evidence = cost.additional.and_then(evidence::threshold).is_some();
    let mut seen = std::collections::HashSet::new();
    for base in cost.mana_options() {
        for &reduction in power_up::ActivationCostReductions::options(reductions) {
            for equivalent in
                power_up::reduced_totals(base, reduction, discounts, u64::from(increase), snow)
                    .into_iter()
                    .flatten()
            {
                let adjusted = payment_cost(equivalent);
                let symbols = supply.as_ref().map(|_| {
                    payment_symbols::Cost::adjusted(equivalent.colored, adjusted, snow, false)
                });
                if wait_for_sacrifice && snow == 0 && equivalent == ManaCost::ZERO {
                    continue;
                }
                // A mana ability used during payment can supply evidence by
                // sacrificing a permanent, even if the pool covers the cost.
                if wait_for_sacrifice
                    || (collect_evidence && equivalent != ManaCost::ZERO)
                    || snow != 0
                    || !payable(pool, adjusted.required, adjusted.generic)
                    || supply
                        .as_ref()
                        .zip(symbols)
                        .is_some_and(|(supply, symbols)| !supply.payable(symbols, None))
                {
                    // A deferred activation locks its symbols, but spending
                    // permissions are evaluated again in the world that pays.
                    emit([0; 6], Some(equivalent), None);
                    continue;
                }
                funding_payments(pool, adjusted.required, adjusted.generic, |payment| {
                    if (cost.alternatives.is_empty() && reductions.is_none())
                        || symbols.is_some()
                        || seen.insert(payment)
                    {
                        emit(payment, None, symbols);
                    }
                });
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn funding_allocations(
    game: &Game,
    pool: [u128; 6],
    lots: &[mana_lots::Lot],
    purpose: mana_lots::Purpose,
    payment: [u64; 6],
    costs: (Option<ManaCost>, Option<payment_symbols::Cost>),
    mut emit: impl FnMut(Vec<[u64; 6]>),
) {
    if costs.0.is_some() {
        emit(Vec::new());
    } else {
        mana_lots::visit_cost_allocations(game, pool, lots, purpose, payment, costs.1, emit);
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn concrete_payment(payment: [u64; 6]) -> Mana {
    payment.map(|n| u32::try_from(n).capacity("mana payment exhausted"))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn reserve_obligations<W: CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
    object: Option<&Object>,
    keywords: impl FnOnce(CardId) -> Keywords,
) -> bool {
    goal.reserve.is_none_or(|(reference, spec)| {
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
        ) {
            return goal.source.as_ref().is_some_and(|(source, ..)| {
                additional_costs::controlled_exile_group_candidate(
                    world, goal.actor, *source, reference, spec.kind,
                )
            });
        }
        if spec.kind.chooses_cost_creature() {
            return object.is_some()
                && additional_costs::chosen_cost_creature_matches(
                    world, goal.actor, reference, spec.kind,
                );
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ReturnSnowLands(_)
        ) {
            return additional_costs::snow_land_return_candidate(world, goal.actor, reference);
        }
        object.is_some_and(|o| {
            if matches!(
                spec.kind,
                EffectChoiceKind::ExileGrantingAttachment
                    | EffectChoiceKind::UnattachGrantingEquipment
            ) {
                return o.generation == reference.generation
                    && o.zone == Zone::Battlefield
                    && (spec.kind != EffectChoiceKind::UnattachGrantingEquipment
                        || goal
                            .source
                            .as_ref()
                            .is_some_and(|(bearer, ..)| o.attached_to == Some(*bearer)));
            }
            o.generation == reference.generation
                && (!spec.kind.is_attached_sacrifice()
                    || goal
                        .source
                        .as_ref()
                        .is_some_and(|(source, ..)| o.attached_to == Some(*source)))
                && Game::additional_object_matches(
                    spec,
                    goal.actor,
                    o,
                    goal.source
                        .as_ref()
                        .is_some_and(|(source, ..)| *source == reference),
                    world.kinds(reference.card),
                    world.mana_value(reference.card),
                    || keywords(reference.card),
                    world.subtypes(reference.card),
                    world.name(reference.card),
                    || world.colors(reference.card),
                    || world.legendary(reference.card),
                    || world.suspected(reference.card),
                )
        })
    })
}
/// A source-exile cost must be legal in the final payment world. Do not reject
/// the initial state: paying mana may first remove its prohibition provider.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn source_exile_payable<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
) -> bool {
    goal.source
        .as_ref()
        .is_none_or(|(source, index, _, definition, ..)| {
            (!definition.activation(*index).cost.exile_self
                || !world.graveyard_exile_prohibited(source.card))
                && (definition.activation(*index).origin
                    != ActivationOrigin::GraveyardBottomLibrary
                    || !world.zone_move_prevented(*source, Zone::Library))
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(
    clippy::too_many_arguments,
    reason = "Actual and projected payment worlds supply independent readiness facts"
)]
fn source_obligations<W: CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
    object: Option<&Object>,
    amounts: CounterAmounts<'_>,
    kinds: u16,
    life: i128,
    mana_activation_life_increase: u64,
    exhaust_reuse_authorized: bool,
    independent_use: bool,
) -> bool {
    let Some((source, index, counters, definition, slot, route)) = goal.source.as_ref() else {
        return true;
    };
    let mut readiness = *definition.activation(*index);
    if exhaust_reuse_authorized {
        readiness.exhaust = false;
    }
    if independent_use
        || definition.activation(*index).lifetime_use_limit()
            && definition.grants_activation(*index)
    {
        readiness.exhaust = false;
        readiness.once_per_turn = false;
        if let ActivationGuard::OncePerIncarnation(condition) = readiness.guard {
            readiness.guard = *condition;
        }
    }
    let ability = &readiness;
    let life_cost = i128::from(ability.cost.life)
        + i128::from(route.extra_life())
        + if ability.mana_production().is_some() {
            i128::from(mana_activation_life_increase)
        } else {
            0
        };
    if life_cost != 0 && life_cost > life {
        return false;
    }
    let current = object.filter(|object| {
        object.zone == ability.source_zone() && object.generation == source.generation
    });
    let requires_source = ability.exerts()
        || ability.cost.tap
        || ability.cost.sacrifice
        || ability.cost.discard
        || ability.cost.exile_self
        || ability.origin == ActivationOrigin::GraveyardBottomLibrary
        || ability.cost.remove.is_some()
        || ability.source_counter_cost().is_some()
        || ability.all_source_counter_cost().is_some()
        || ability.cost.loyalty.is_some();
    if let Some(object) = current {
        let mut ready_object = object.clone();
        if slot.is_some() {
            ready_object.used_abilities = 0;
        }
        Game::object_activation_available_with_kinds(
            world,
            source.card,
            &ready_object,
            amounts,
            kinds,
            life,
            ability,
            if slot.is_some() { 0 } else { *index as usize },
            goal.actor,
            true,
        ) && amounts.contains(counters)
            && amounts
                .get(CounterKind::Loyalty)
                .saturating_sub(counters.get(CounterKind::Loyalty))
                >= ability
                    .cost
                    .loyalty
                    .filter(|change| *change < 0)
                    .map_or(0, |change| u64::from(change.unsigned_abs()))
    } else {
        // The activated ability already exists independently of its source.
        // Only unpaid costs that use that incarnation require it to remain.
        !requires_source
    }
}

/// Upper bound on total mana gained by all remaining uses of one pure mana
/// ability. Converters may improve colors but cannot create spendable quantity.
/// Overlapping resource/life/counter costs across abilities are deliberately
/// counted independently: this can only overestimate what a legal path gains.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn activation_gain_upper<'a>(
    ability: &ActivatedAbility,
    production: ManaProduction,
    counters: impl Into<CounterAmounts<'a>>,
    life: i128,
    discount: u32,
) -> u128 {
    let counters = counters.into();
    let mut produced = 0;
    production.visit(|mana| {
        produced = produced.max(mana.into_iter().map(u128::from).sum::<u128>());
        false
    });
    let cost = ability.cost;
    let paid = cost
        .mana_options()
        .map(|option| {
            u128::from(option.generic.saturating_sub(discount))
                + option.colored.into_iter().map(u128::from).sum::<u128>()
        })
        .min()
        .unwrap(); // mana_options always includes the primary cost.
    let gain = produced.saturating_sub(paid);
    if gain == 0 {
        return 0;
    }
    // A true repeatable positive engine keeps an unbounded upper bound. Exact
    // reachability still determines whether its seed cost/colors are attainable.
    let mut uses = if cost.tap || ability.has_use_limit() {
        1
    } else {
        u128::MAX
    };
    if cost.life > 0 {
        uses = uses.min(life.max(0) as u128 / u128::from(cost.life));
    }
    if let Some((kind, amount)) = cost.remove
        && amount > 0
    {
        uses = uses.min(counters.available(kind) / u128::from(amount));
    }
    uses.saturating_mul(gain)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
    // Paying costs can remove a negative modifier or change a scaling count.
    // Current power is not an upper bound on later production. Real moves still
    // evaluate exact borrowed-world power; only pruning uses this loose ceiling.
    fn potential_static_tap_mana(&self) -> impl Iterator<Item = ManaProduction> + '_ {
        self.static_sources()
            .iter()
            .filter_map(|&id| {
                let object = ability_world::CharacteristicWorld::object(self, id);
                (object.zone == Zone::Battlefield).then_some(object.card)
            })
            .flat_map(|card| {
                card.static_ability_groups().iter().flat_map(move |group| {
                    group.fragments.iter().map(move |fragment| (card, fragment))
                })
            })
            .filter_map(|(card, fragment)| match *fragment {
                crate::cards::StaticAbilityFragment::LandMana { production, .. }
                | crate::cards::StaticAbilityFragment::ControlledPermanentTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::SourceConditionalTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::ControlledTokenTapMana {
                    production, ..
                }
                | crate::cards::StaticAbilityFragment::ControlledSubtypeTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::ControlledKindOrSubtypeTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::ControlledKindAndSubtypeTapMana {
                    production,
                    ..
                }
                | crate::cards::StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(
                    production,
                )
                | crate::cards::StaticAbilityFragment::OtherControlledPermanentTapMana(
                    production,
                ) => Some(production),
                fragment => fragment
                    .controlled_subtype_mana_template(card, true)
                    .and_then(|(_, slot)| card.activation(slot).mana_production()),
            })
            .chain(
                self.game
                    .state
                    .self_granted_abilities
                    .as_deref()
                    .into_iter()
                    .flatten()
                    .filter_map(|row| {
                        row.kind
                            .controlled_tap_mana()
                            .map(|(_, production)| production)
                    }),
            )
    }
    fn production_upper(&self, production: ManaProduction) -> ManaProduction {
        match production.base() {
            ManaProduction::TapSourcePowerChoice { mask }
            | ManaProduction::TapGreatestControlledCreaturePower { colors: mask } => {
                ManaProduction::Choice {
                    mask,
                    amount: u32::MAX,
                }
            }
            ManaProduction::Devotion => ManaProduction::any_color(u32::MAX),
            ManaProduction::TapChoiceAtCreaturePowerThreshold {
                colors,
                below,
                at_least,
                ..
            } => ManaProduction::Choice {
                mask: colors,
                amount: u32::from(below.max(at_least)),
            },
            ManaProduction::TapManaAtCreaturePowerThreshold {
                color,
                below,
                at_least,
                ..
            } => {
                let mut mana = [0; 6];
                mana[usize::from(color)] = u32::from(below.max(at_least));
                ManaProduction::Fixed(mana)
            }
            ManaProduction::SourcePowerSplit { first, second } => {
                let mut mana = [0; 6];
                mana[first.index()] = u32::MAX;
                mana[second.index()] = u32::MAX;
                ManaProduction::Fixed(mana)
            }
            ManaProduction::Split(split) => {
                let mut mana = [0; 6];
                let upper = split.total.min(u64::from(u32::MAX)) as u32;
                mana[split.first.index()] = upper;
                mana[split.second.index()] = upper;
                ManaProduction::Fixed(mana)
            }
            ManaProduction::DistinctCreaturePowers => ManaProduction::any_color(u32::MAX),
            ManaProduction::LinkedExileCardColor
            | ManaProduction::SourceColorsWithOtherActivation
            | ManaProduction::SourceColors
            | ManaProduction::CommanderIdentity
            | ManaProduction::TapLegendaryPermanentColor => ManaProduction::any_color(1),
            ManaProduction::ChoiceStat { colors, .. } => ManaProduction::Choice {
                mask: colors,
                amount: u32::MAX,
            },
            ManaProduction::AnyColorChangingSource(amount) => ManaProduction::any_color(amount),
            ManaProduction::SacrificeManaValue(_) => {
                production.with_sacrifice_mana_value(u64::from(u32::MAX))
            }
            ManaProduction::SourcePower { color } => {
                let mut mana = [0; 6];
                mana[usize::from(color)] = u32::MAX;
                ManaProduction::Fixed(mana)
            }
            // Each type can appear on every represented object after costs.
            // This is only a pruning bound; exact moves still count the final world.
            ManaProduction::CountSubtype { color, .. } => {
                let mut mana = [0; 6];
                mana[usize::from(color)] =
                    u32::try_from(self.game.state.objects.len()).unwrap_or(u32::MAX);
                ManaProduction::Fixed(mana)
            }
            ManaProduction::MonocoloredPermanentColors
            | ManaProduction::CraftMaterialColors
            | ManaProduction::ColorsAmongControlledPermanents
            | ManaProduction::ChosenColor => ManaProduction::Fixed([1, 1, 1, 1, 1, 0]),
            ManaProduction::ChosenColorAmount(amount) => {
                ManaProduction::Fixed([amount, amount, amount, amount, amount, 0])
            }
            value => value,
        }
    }

    fn set_purpose(&mut self, purpose: mana_lots::Purpose) {
        self.purpose = purpose;
        if self.inheritance_possible
            && let mana_lots::Purpose::Spell(spell) = purpose
            && let Some(card) = spell.library_departure
        {
            let owner = self.game.state.objects[card as usize].owner;
            if self.game.top_library_card(owner) == Some(card) {
                self.hidden_library_tops |= 1 << owner.index();
            }
        }
        let needs_convoke_resources = matches!(purpose, mana_lots::Purpose::Spell(spell) if convoke::potential(self, spell.card, spell.cast_from_exile));
        self.convoke |= needs_convoke_resources;
        let needs_improvise_resources = matches!(purpose, mana_lots::Purpose::Spell(spell) if improvise::potential(self, spell.card));
        let needs_delve_resources =
            matches!(purpose, mana_lots::Purpose::Spell(_)) && delve::potential(self);
        if self.activation_tap_payment.is_none()
            && !needs_convoke_resources
            && !needs_improvise_resources
            && !needs_delve_resources
        {
            return;
        }
        self.include_missing_resources(|_, o| {
            o.zone == Zone::Battlefield || needs_delve_resources && o.zone == Zone::Graveyard
        });
    }

    /// Retain each new witness once in object order, without looking up
    /// every ID in the growing projection or rescanning all attackers.
    /// An object absent from the projection still has its real game value.
    fn include_missing_resources(&mut self, include: impl Fn(CardId, &Object) -> bool) {
        let state = &self.game.state;
        let mut indexed = vec![(false, false); state.objects.len()];
        for r in &self.resources {
            indexed[r.id as usize].0 = true;
        }
        for attacker in &state.attackers {
            indexed[attacker.card as usize].1 = true;
        }
        for (id, (object, (present, attacking))) in state.objects.iter().zip(indexed).enumerate() {
            let id = id as CardId;
            if !present && include(id, object) {
                self.resources.push(Resource {
                    id,
                    object: object.clone(),
                    attacking,
                });
            }
        }
    }
    fn improvise_available(&self) -> bool {
        matches!(self.purpose, mana_lots::Purpose::Spell(spell) if improvise::available(self, self.actor, spell.card))
    }
    fn convoke_available(&self) -> bool {
        match self.purpose {
            mana_lots::Purpose::Spell(spell) => {
                convoke::available(self, self.actor, spell.card, spell.cast_from_exile)
            }
            _ => self.convoke,
        }
    }
    fn set_tap_payment(&mut self, payment: Option<waterbend::TapPayment>) {
        if self.activation_tap_payment != payment {
            self.activation_tap_payment = payment;
            self.set_purpose(self.purpose);
        }
    }

    fn has_contributions(&self) -> bool {
        self.convoke_available()
            || self.improvise_available()
            || self.delve_available()
            || self.activation_tap_payment.is_some()
    }
    pub(super) fn delve_available(&self) -> bool {
        matches!(self.purpose, mana_lots::Purpose::Spell(spell) if delve::available(self, self.actor, spell.card))
    }
    fn from_game(game: &'g Game, goal: &FundingGoal) -> Self {
        Self::from_game_with_convoke(game, goal, false)
    }
    fn active_melds(&self) -> impl Iterator<Item = &meld::MeldedPermanent> {
        self.roles()
            .into_iter()
            .flat_map(|roles| &roles.melded_permanents)
            .filter(move |row| {
                self.object(row.object.card).zone == Zone::Battlefield
                    && self.reference(row.object.card) == row.object
            })
    }
    fn active_merges(&self) -> impl Iterator<Item = &mutate::MergedPermanent> {
        self.roles()
            .and_then(|roles| roles.merged.as_ref())
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(move |row| {
                self.object(row.object.card).zone == Zone::Battlefield
                    && self.reference(row.object.card) == row.object
            })
    }
    fn projected_face_down_physical(&self, object: ObjectRef) -> Option<Card> {
        self.entry_projection.as_ref().map_or_else(
            || self.game.face_down_physical(object),
            |projection| {
                projection
                    .manifested
                    .iter()
                    .find(|(reference, _)| *reference == object)
                    .map(|(_, card)| *card)
            },
        )
    }
    fn project_copy_departure(
        &mut self,
        before: ObjectRef,
        after: ObjectRef,
        from: Zone,
        merge: Option<&mutate::MergedPermanent>,
    ) {
        let index = self.copy_recipes.as_ref().and_then(|rows| {
            rows.binary_search_by_key(&before.card, |row| row.object.card)
                .ok()
                .filter(|&index| rows[index].object == before)
        });
        let recipe = self
            .temporary_copy_rows_state()
            .as_ref()
            .and_then(|rows| rows.iter().find(|row| row.object == before))
            .map_or_else(
                || index.map(|index| self.copy_recipes.as_ref().unwrap()[index].recipe),
                |row| row.original_recipe,
            );
        if let Some(index) = index {
            self.copy_recipes.as_mut().unwrap().remove(index);
        }
        // Restore the component's own identity, as in commit_planned_zone_move.
        let retained = if let Some(merged) = merge {
            merged.anchor_recipe.as_deref().copied()
        } else {
            recipe.filter(|_| !self.object(after.card).loses_copy_recipe_on_move(from))
        };
        if let Some(recipe) = retained {
            let rows = self.copy_recipes.get_or_insert_default();
            let index = rows.partition_point(|row| row.object.card < after.card);
            rows.insert(
                index,
                copies::CopyRow {
                    object: after,
                    recipe,
                },
            );
        }
        if self
            .copy_recipes
            .as_ref()
            .is_some_and(|rows| rows.is_empty())
        {
            self.copy_recipes = None;
        }
        if let Some(p) = self.entry_projection.as_mut() {
            p.copy_origins.retain(|(object, _)| *object != before);
            p.provided_origins.retain(|(object, _)| *object != before);
            if let Some(rows) = p.temporary_copies.as_mut() {
                rows.retain(|row| row.object != before);
            }
            if p.temporary_copies
                .as_ref()
                .is_some_and(|rows| rows.is_empty())
            {
                p.temporary_copies = None;
            }
        }
    }
    fn from_game_with_convoke(game: &'g Game, goal: &FundingGoal, convoke: bool) -> Self {
        Self::with_counter_bearers(game, goal, convoke, false)
    }
    fn with_counter_bearers(
        game: &'g Game,
        goal: &FundingGoal,
        convoke: bool,
        spell_counter_cost: bool,
    ) -> Self {
        let activation_tap_payment =
            goal.source
                .as_ref()
                .and_then(|(source, index, _, definition, ..)| {
                    waterbend::TapPayment::for_activation(
                        definition.activation(*index),
                        *source,
                        None,
                    )
                });
        // A prerequisite need not itself produce mana (e.g. a changeling for
        // Mox Jasper). Keep only relevant owned witnesses, including removable
        // mana sources, so virtual sacrifices invalidate later guarded moves.
        let retain_permanent_counter_bearers = spell_counter_cost
            || game
                .state
                .announcing
                .as_ref()
                .is_some_and(Announcement::flashback_counter_x)
            || goal.source.as_ref().is_some_and(|(_, index, _, card, ..)| {
                card.activation(*index).cost.additional.is_some_and(|cost| {
                    matches!(
                        cost.kind,
                        EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
                            | EffectChoiceKind::RemovePermanentCounters { .. }
                            | EffectChoiceKind::RemoveOtherPermanentCounters { .. }
                    )
                })
            });
        let inheritance_possible = inherited_activations::has_provider(game);
        let mut subtypes = Vec::new();
        let mut graveyard_mana_cost = false;
        let mut sacrifice_mana_cost = false;
        let mut tap_mana_cost = false;
        let mut power_sensitive = false;
        let mut color_count_sensitive = false;
        // Loyalty thresholds must retain all battlefield objects: a projected
        // payment can change control or type before a later guarded mana action.
        let mut loyalty_threshold_sensitive =
            goal.source
                .as_ref()
                .is_some_and(|(_, index, _, definition, ..)| {
                    matches!(
                        definition.activation(*index).guard,
                        ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast { .. }
                    )
                });
        for (id, object) in game.state.objects.iter().enumerate() {
            if (object.zone == Zone::Battlefield && object.controller == goal.actor)
                || (matches!(object.zone, Zone::Hand | Zone::Graveyard)
                    && object.owner == goal.actor)
            {
                let borrowed = borrowed_activations::abilities(game, id as CardId);
                let printed_or_self_granted = object
                    .card
                    .activations()
                    .iter()
                    .chain(
                        game.state
                            .self_granted_abilities
                            .as_deref()
                            .into_iter()
                            .flatten()
                            .filter(|row| row.recipient == game.object_ref(id as CardId))
                            .filter_map(|row| {
                                row.kind
                                    .activation()
                                    .map(|ability| row.granting_card.activation(ability))
                            }),
                    )
                    .filter_map(|ability| Some((ability, ability.mana_production()?)));
                let acquired = borrowed
                    .into_iter()
                    .filter_map(|ability| Some((ability.rules(), ability.mana_production()?)));
                for (ability, production) in printed_or_self_granted.chain(acquired) {
                    color_count_sensitive |=
                        matches!(
                            production.base(),
                            ManaProduction::ColorsAmongControlledPermanents
                                | ManaProduction::TapLegendaryPermanentColor
                                | ManaProduction::MonocoloredPermanentColors
                                | ManaProduction::ChoiceStat { .. }
                                | ManaProduction::Devotion
                                | ManaProduction::AnyColorChangingSource(_)
                        ) || matches!(ability.guard, ActivationGuard::ControlColorsAtLeast(_))
                            || matches!(
                                ability.mana_followup(),
                                Some(ManaFollowup::GainLifeIfControlsAny { .. })
                            );
                    loyalty_threshold_sensitive |= matches!(
                        ability.guard,
                        ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast { .. }
                    );
                    power_sensitive |= matches!(
                        production.base(),
                        ManaProduction::SourcePower { .. }
                            | ManaProduction::SourcePowerSplit { .. }
                            | ManaProduction::TapSourcePowerChoice { .. }
                            | ManaProduction::TapGreatestControlledCreaturePower { .. }
                            | ManaProduction::TapManaAtCreaturePowerThreshold { .. }
                            | ManaProduction::TapChoiceAtCreaturePowerThreshold { .. }
                            | ManaProduction::DistinctCreaturePowers
                    );
                    sacrifice_mana_cost |= ability.cost.additional.is_some_and(|cost| {
                        matches!(
                            cost.kind.payment_kind(),
                            EffectChoiceKind::Sacrifice | EffectChoiceKind::Forage
                        )
                    });
                    tap_mana_cost |= ability.cost.additional.is_some_and(|cost| {
                        matches!(cost.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                    });
                    graveyard_mana_cost |= ability.cost.additional.is_some_and(|cost| {
                        matches!(
                            cost.kind,
                            EffectChoiceKind::ExileGraveyard
                                | EffectChoiceKind::Forage
                                | EffectChoiceKind::CollectEvidence(_)
                        )
                    });
                    if let ManaProduction::CountSubtype { subtype, .. } = production.base()
                        && !subtypes.contains(&subtype)
                    {
                        subtypes.push(subtype);
                    }
                    for subtype in ability.guard.subtypes() {
                        if !subtypes.contains(subtype) {
                            subtypes.push(*subtype);
                        }
                    }
                }
            }
        }
        // Manual search keeps even dormant providers for later zone changes.
        // Automatic validation stops before projecting entries or replacements.
        // A hidden card must not cause us to retain both libraries and thereby
        // change whether an evidence frame fits the automatic work limit.
        let automatic = auto_tap::limits::active();
        let life_replacement_possible = game.state.objects.iter().any(|object| {
            if automatic && !matches!(object.zone, Zone::Battlefield | Zone::Command) {
                return false;
            }
            object.card.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                            | StaticAbilityFragment::TransformOnLethalLifeLoss { .. }
                    )
                })
            })
        });
        // An ordinary permanent can gain a mana action from another permanent.
        // Retain controlled recipients even if their current type or ability
        // layer would hide the grant. The projected world tests it at use time.
        let acquired_tap_mana_grants = game
            .state
            .self_granted_abilities
            .as_deref()
            .into_iter()
            .flatten()
            .filter(|row| row.kind.controlled_tap_mana().is_some());
        let has_controlled_tap_mana_grant = acquired_tap_mana_grants.clone().next().is_some()
            || game.state.static_sources.iter().any(|&id| {
                let provider = &game.state.objects[id as usize];
                provider.zone == Zone::Battlefield
                    && provider.controller == goal.actor
                    && provider.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ControlledPermanentTapMana { .. }
                                    | StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                                    | StaticAbilityFragment::ControlledTokenTapMana { .. }
                                    | StaticAbilityFragment::ControlledSubtypeTapMana { .. }
                                    | StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. } | StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. }
                                    | StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_)
                                    | StaticAbilityFragment::OtherControlledPermanentTapMana(_)
                            ) || fragment.controlled_subtype_mana_template(provider.card, true).is_some()
                        })
                    })
            });
        let shared_linked_activations = borrowed_activations::has_shared_links(game);
        // The mana recipient can have no printed mana ability, and sacrificing
        // the linked source can restore its recipients' original abilities.
        let treasure_forms: Vec<_> = game
            .state
            .roles
            .iter()
            .flat_map(|roles| &roles.source_linked_effects)
            .filter(|row| {
                row.kind.grants_treasure_mana() && source_linked_effects::active(game, row)
            })
            .collect();
        let resources = game
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                (matches!(object.zone, Zone::Hand | Zone::Graveyard) && object.owner == goal.actor
                    && object.card.activations().iter().any(|a| a.source_zone() == object.zone && a.mana_production().is_some()))
                    || (life_replacement_possible && object.zone == Zone::Library && object.is_card())
                    || shared_linked_activations && object.zone == Zone::Exile
                        && game.state.borrowed_links.as_ref().unwrap().iter().any(|link| {
                            link.shared && link.exiled.card == *id as CardId
                        })
                    || ((graveyard_mana_cost || inheritance_possible) && object.zone == Zone::Graveyard && object.owner == goal.actor && object.is_card())
                    || game.plot_payment().is_some_and(|request| request.object.card == *id as CardId)
                    || (object.zone == Zone::Command && object.card.is_emblem())
                    || game.enlist_contributors().any(|object| object.card == *id as CardId)
                    || goal.reserve
                    .is_some_and(|(reference, _)| reference.card == *id as CardId)
                    || goal
                        .source.as_ref()
                        .is_some_and(|(source, ..)| source.card == *id as CardId)
                    || object.zone == Zone::Battlefield
                        && acquired_tap_mana_grants.clone().any(|row| row.recipient.card == *id as CardId)
                    || object.zone == Zone::Battlefield
                        && treasure_forms.iter().any(|row| {
                            row.source.card == *id as CardId || row.recipient.card == *id as CardId
                        })
                    || object.zone == Zone::Battlefield
                        && game.state.linked_choices.as_ref().is_some_and(|data|
                            data.null_cast_links.iter().any(|link| link.source.card == *id as CardId))
                    || object.zone == Zone::Battlefield
                        && (inheritance_possible || shared_linked_activations || retain_permanent_counter_bearers || color_count_sensitive || life_replacement_possible || loyalty_threshold_sensitive || sacrifice_mana_cost || tap_mana_cost || game.sacrifice_prohibition_source(*id as CardId) || zone_replacements::card_provides_prevention(object.card) || {
                                #[cfg(feature = "test-support")] { zone_replacements::TEST_PREVENT_PROVIDER.with(|p| p.get() == Some(game.object_ref(*id as CardId))) }
                                #[cfg(not(feature = "test-support"))] { false }
                            } || game.state.controls.is_some()
                            || game.state.copy_recipes.as_ref().is_some_and(|rows| rows.iter().any(|row|
                                row.object.card == *id as CardId && row.object == game.object_ref(*id as CardId)))
                            || object.card.has_cast_origin_abilities() || object.card.borrows_activations() || object.card.has_activation_mana_flexibility()
                            || object.card.is_attachment_source()
                            || characteristic_layers::has_equipment_form(game, *id as CardId) || returned_auras::row(game, *id as CardId).is_some()
                            || game.state.attachment_sources.iter().any(|&provider| game.state.objects[provider as usize].attached_to == Some(game.object_ref(*id as CardId)))
                            || !object.card.keyword_grants().is_empty()
                            || !object.card.counter_keyword_grants().is_empty()
                            || object.card.static_ability_groups().iter().any(|group| {
                                group.fragments.iter().any(|fragment| matches!(
                                    fragment,
                                    StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords { .. }
                                    | StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(_)
                                        | StaticAbilityFragment::ControlledActivationReduction { .. }
                                        | StaticAbilityFragment::BoastReductionPerControlledSubtype(_)
                                        | StaticAbilityFragment::OtherEquipActivationReduction(_)
                                        | StaticAbilityFragment::EquipActivationReductionIf { .. }
                                        | StaticAbilityFragment::ControlledCreatureKindBonus { .. }
                                        | StaticAbilityFragment::ControlledLegendaryCreatureScaling { .. }
                                        | StaticAbilityFragment::EntryChosenPermanentBonus(_)
                                        | StaticAbilityFragment::EntryChosenPermanentKeywords(_)
                                        | StaticAbilityFragment::ProtectionFromChosenManaValueParity
                                        | StaticAbilityFragment::ProtectionExceptChosenManaValue
                                        | StaticAbilityFragment::SourceNoncreatureBelowDevotion { .. }
                                        | StaticAbilityFragment::DevotionIncrease(_)
                                        | StaticAbilityFragment::ControlledKindAndSubtypeKeywords { .. }
                                        | StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
                                        | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                                        | StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. }
                                        | StaticAbilityFragment::ControlledNonlandTapManaBonus
                                        | StaticAbilityFragment::ControlledBasicLandManaMultiplier(_)
                                        | StaticAbilityFragment::ControlledTapManaMultiplier(_)
                                        | StaticAbilityFragment::ControlledLandsAllBasicTypes
                                        | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                                        | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                                        | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                                        | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                                        | StaticAbilityFragment::ControlledNonlandAllColors
                                        | StaticAbilityFragment::SourceAdditionalCardTypes(_)
                                        | StaticAbilityFragment::SourceArtifactCreatureWhileControlNamed { .. }
                                        | StaticAbilityFragment::SourceConditionalTapMana { .. }
                                        | StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                                        | StaticAbilityFragment::ControlledTokenTapMana { .. }
                                        | StaticAbilityFragment::ControlledArtifactActivation(_)
                                        | StaticAbilityFragment::ControlledLandActivation(_)
                                        | StaticAbilityFragment::GraveyardArtifactActivation(_)
                                        | StaticAbilityFragment::HandCreatureActivation(_)
                                        | StaticAbilityFragment::ControlledCreatureActivation(_)
                        | StaticAbilityFragment::ControlledCreatureKeywordActivation { .. }
                        | StaticAbilityFragment::ControlledCreatureKeywordGrant { .. }
                                        | StaticAbilityFragment::ControlledSubtypeActivation { .. }
                                        | StaticAbilityFragment::ControlledNontokenCreatureActivation(_)
                                        | StaticAbilityFragment::ControlledFaceDownCreatureActivation(_)
                                        | StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. }
                                        | StaticAbilityFragment::GrantRiotToOtherControlledSubtype(_)
                                        | StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana
                                        | StaticAbilityFragment::ControlledAdventureCreatureEntryCounter
                                        | StaticAbilityFragment::OtherControlledNonHumanEntryCounter
                                        | StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(_)
                                        | StaticAbilityFragment::ControlledCreatureRecipientScaling { .. }
                                ))
                            })
                            || object.card.static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment| matches!(fragment, crate::cards::StaticAbilityFragment::NamedActivationGenericIncrease(_) | crate::cards::StaticAbilityFragment::NamedNonmanaActivationGenericIncrease(_) | StaticAbilityFragment::SourceManaActivationAdditionalLife(_) | crate::cards::StaticAbilityFragment::ActivatedPermanentKindsProhibited(_) | crate::cards::StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(_) | crate::cards::StaticAbilityFragment::AttachedActivationsProhibited | crate::cards::StaticAbilityFragment::ActivateControlledCreaturesAsHaste | crate::cards::StaticAbilityFragment::ReuseExhaustBeforeFirstActivationOwnTurn | crate::cards::StaticAbilityFragment::NinjutsuActivationReduction(_) | crate::cards::StaticAbilityFragment::OtherControlledExhaustGenericReduction(_) | crate::cards::StaticAbilityFragment::ArtifactTokenActivationReduction(_) | crate::cards::StaticAbilityFragment::ControlledLandTapManaBonus(_) | crate::cards::StaticAbilityFragment::ControlledCreatureTapManaBonus(_) | crate::cards::StaticAbilityFragment::ControlledLandColorlessTapManaBonus | crate::cards::StaticAbilityFragment::ControlledPermanentColorlessTapManaBonus | crate::cards::StaticAbilityFragment::ControlledArtifactTokenTapManaBonus | crate::cards::StaticAbilityFragment::BasicLandTapManaBonus(_) | crate::cards::StaticAbilityFragment::AttachmentManaBonus(_) | crate::cards::StaticAbilityFragment::ControlledPermanentKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledPermanentAllKindsKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledPermanentAllKindsKeywordsAtSourceCounters { .. } | crate::cards::StaticAbilityFragment::ControlledOtherCounteredCreatureKeywords(..) | crate::cards::StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard { .. } | crate::cards::StaticAbilityFragment::ControlledTransformedKeywordsAndWard { .. } | crate::cards::StaticAbilityFragment::ControlledEquippedCreatureKeywords(_) | crate::cards::StaticAbilityFragment::ConditionalEquippedCreatureKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledTappedKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledUntappedCreatureKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureScaling { .. } | crate::cards::StaticAbilityFragment::AttachedAllCreatureTypes | crate::cards::StaticAbilityFragment::OpponentPlayerAttackerKeywords(..) | crate::cards::StaticAbilityFragment::EnchantedPlayerAttackerKeywords(..) | crate::cards::StaticAbilityFragment::ControlledSubtypeKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledUntappedSubtypeKeywords { .. } | crate::cards::StaticAbilityFragment::LandMana { .. } | crate::cards::StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_) | crate::cards::StaticAbilityFragment::OtherControlledPermanentTapMana(_) | crate::cards::StaticAbilityFragment::ControlledPermanentTapMana { .. } | crate::cards::StaticAbilityFragment::ControlledSubtypeTapMana { .. } | StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. } | StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. } | crate::cards::StaticAbilityFragment::ControlledArtifactFood(_) | crate::cards::StaticAbilityFragment::OtherCreaturesFood(_) | crate::cards::StaticAbilityFragment::ChosenCreatureType | crate::cards::StaticAbilityFragment::ControlledCreatureSubtype { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureWithCounterSubtype { .. } | crate::cards::StaticAbilityFragment::ControlledForeignOwnedCreatureSubtype(_) | crate::cards::StaticAbilityFragment::OtherControlledEntryCountersByManaValue { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureEntryCountersForLandsEntered | crate::cards::StaticAbilityFragment::SourceOffTurnCreature | crate::cards::StaticAbilityFragment::CreatureGroupBonus { .. } | crate::cards::StaticAbilityFragment::CreatureGroupTapStateBonus { .. } | crate::cards::StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus { .. } | crate::cards::StaticAbilityFragment::CreatureGroupScaling { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureBonusPerSubtype { .. } | crate::cards::StaticAbilityFragment::NontokenCreatureBonusPerSameName | crate::cards::StaticAbilityFragment::ControlledLegendaryCreatureBonus(_) | crate::cards::StaticAbilityFragment::ChosenBasicLandType | StaticAbilityFragment::ChosenBasicLandTypeInAddition | crate::cards::StaticAbilityFragment::ChosenModifier(..) | crate::cards::StaticAbilityFragment::DeathBaronLord | crate::cards::StaticAbilityFragment::SourceCounterSubtype { .. } | crate::cards::StaticAbilityFragment::SourceCounterCreature { .. } | crate::cards::StaticAbilityFragment::SourceAdditionalCreature { .. } | crate::cards::StaticAbilityFragment::SourceCelebrationCreatureForm { .. } | crate::cards::StaticAbilityFragment::SourceTappedCreatureTypes(_) | crate::cards::StaticAbilityFragment::SourceControllerTurnCreatureTypes(_) | crate::cards::StaticAbilityFragment::SourceGraveyardAllTypes { .. } | crate::cards::StaticAbilityFragment::SourceConditionalKeywords { .. } | crate::cards::StaticAbilityFragment::SourceCounterKeywords { .. } | crate::cards::StaticAbilityFragment::SourcePlusOnePlacedKeywords(..) | crate::cards::StaticAbilityFragment::PlusOnePlacedKeywords { .. } | crate::cards::StaticAbilityFragment::CounterKeywordOwnTurn(..) | crate::cards::StaticAbilityFragment::CounterKeywordOther(..))))
                            || object.controller == goal.actor
                                && subtypes
                                    .iter()
                                    .any(|subtype| game.has_subtype(*id as CardId, subtype))
                            || (object.controller == goal.actor
                                && (has_controlled_tap_mana_grant
                                    || (convoke
                                    && game.object_kinds(*id as CardId, object) & 1 != 0)
                                    || game.state.self_granted_abilities.as_deref().into_iter().flatten().any(|row|
                                        row.recipient == game.object_ref(*id as CardId) && row.kind.activation().is_some_and(|ability| row.granting_card.activation(ability).mana_production().is_some()))
                                    || object.card.mana_color().is_some()
                                    || game.object_kinds(*id as CardId, object) & 2 != 0
                                    || object
                                        .card
                                        .activations()
                                        .iter()
                                        .any(|ability| ability.mana_production().is_some()))))
            })
            .map(|(id, object)| Resource {
                id: id as CardId,
                attacking: game.state.attackers.iter().any(|a| a.card == id as CardId),
                object: object.clone(),
            })
            .collect();
        let mut result = Self {
            prospective_entrant: None,
            enduring_story: game.state.players.each_ref().map(|p| p.enduring_story),
            artifact_activated: [Player::P0, Player::P1].map(|player| {
                game.artifact_activated_this_turn(player)
                    || (goal.actor == player
                        && goal.source.as_ref().is_some_and(
                            |(source, ability, _, definition, slot, _)| {
                                // A resumed payment can change the source's types after announcement.
                                let active = game
                                    .state
                                    .announcing
                                    .iter()
                                    .chain(game.state.mana_announcement_stack.iter().flat_map(
                                        |frames| {
                                            frames.iter().rev().map(|frame| &frame.announcement)
                                        },
                                    ))
                                    .find(|a| {
                                        a.item.kind
                                            == StackKind::ActivatedAbility { ability: *ability }
                                            && a.item.controller == player
                                            && a.item.borrowed_slot == *slot
                                            && a.item.source.is_some_and(|s| {
                                                s.object == *source && s.card == *definition
                                            })
                                    });
                                active.map_or_else(
                                    || game.is_exact_artifact_permanent(*source),
                                    |a| a.item.began_artifact_activation(),
                                )
                            },
                        ))
            }),
            exhaust_activated: game
                .state
                .players
                .each_ref()
                .map(|p| p.turn_facts.exhaust_activated_this_turn),
            permanent_left_battlefield: game
                .state
                .players
                .each_ref()
                .map(|p| p.turn_facts.permanent_left_battlefield),
            void_active_this_turn: game.state.void_active_this_turn,
            damage_history: None,
            exhaust_source_reuse_authorized: game.exhaust_reuse_authorized_for_goal(goal),
            source_use_independent: game.self_granted_goal(goal),
            copy_recipes: game.state.copy_recipes.clone(),
            cast_costs: None,
            entry_projection: None,
            continuation: None,
            continuation_memo: None,
            active_mana_keys: None,
            cost_group: game
                .state
                .announcing
                .as_ref()
                .filter(|a| !a.additional_paid)
                .and_then(|a| {
                    let spec = a.additional_cost()?;
                    if !matches!(
                        spec.kind.payment_kind(),
                        EffectChoiceKind::TapPermanents(_)
                            | EffectChoiceKind::SacrificeRange { .. }
                            | EffectChoiceKind::SacrificePermanents(_)
                            | EffectChoiceKind::ReturnSnowLands(_)
                            | EffectChoiceKind::ExileGraveyardRange { .. }
                            | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                            | EffectChoiceKind::ExileGraveyardCards(_)
                            | EffectChoiceKind::ExileHandCardsOfColor { .. }
                            | EffectChoiceKind::DiscardCards(_)
                            | EffectChoiceKind::DiscardXCards(Some(_))
                    ) {
                        return None;
                    }
                    Some((spec, a.additional_group.as_ref()?.to_vec()))
                }),
            sacrifice_group: game
                .state
                .announcing
                .as_ref()
                .filter(|a| {
                    !a.additional_paid
                        && a.additional_cost().is_some_and(|s| {
                            matches!(s.kind, EffectChoiceKind::SacrificeDifferentNames(_))
                        })
                })
                .and_then(|a| a.additional_group.as_ref())
                .map_or_else(Vec::new, |g| g.to_vec()),
            graveyard_borrowing: game.state.graveyard_borrowing.clone(),
            borrowed_slots: game.state.borrowed_slots.clone(),
            self_grant_uses: Vec::new(),
            borrowed_uses: game
                .state
                .borrowed_uses
                .as_ref()
                .map_or_else(Vec::new, |rows| {
                    rows.iter()
                        .filter(|row| row.lifetime || row.turn == game.state.turn)
                        .map(|row| (row.source, row.slot))
                        .collect()
                }),
            game,
            inheritance_possible,
            hidden_library_tops: 0,
            convoke,
            activation_tap_payment,
            power_sensitive: power_sensitive || color_count_sensitive,
            creatures_died: game.state.creatures_died_this_turn,
            nontoken_creatures_died: game.state.nontoken_creatures_died_this_turn,
            non_zombie_creature_died: game.state.non_zombie_creature_died_this_turn,
            controlled_creatures_died: game
                .state
                .players
                .each_ref()
                .map(|p| p.controlled_creatures_died_this_turn),
            graveyard_left: game
                .state
                .players
                .each_ref()
                .map(|p| p.cards_left_graveyard_this_turn),
            food_sacrificed: game
                .state
                .players
                .each_ref()
                .map(|p| p.food_sacrificed_this_turn),
            zone_change_turn_history: game.zone_change_turn_history(),
            plus_one_counter_recipients: game.plus_one_counter_recipients(),
            actor: goal.actor,
            life_lost: game.state.players.each_ref().map(|p| p.life_lost_this_turn),
            life_gained: game
                .state
                .players
                .each_ref()
                .map(|p| p.life_gained_this_turn),
            active: game.state.active,
            day_night: game.state.day_night,
            mana: game.state.players[goal.actor.index()].mana.map(u128::from),
            lots: game.mana_lots(goal.actor).to_vec(),
            spell_lot_demand: Some(goal.mana_total()),
            purpose: game.funding_purpose(goal),
            payment_source: goal.source.as_ref().map(|(source, ..)| *source),
            payment_mana_life_increase: game.mana_activation_life_increase_for_goal(goal),
            required_face_up: game.face_up_payment().map(|request| request.object),
            contributors: game.contributor_requirement(goal),
            payment_departures: Vec::new(),
            watched_sources: Vec::new(),
            life: game.state.players[goal.actor.index()].life,
            other_life: game.state.players[goal.actor.other().index()].life,
            life_replacement_possible,
            resources,
            named_counters: game.state.named_counters.clone(),
            counter_placement_history: game.state.counter_placement_history.clone(),
        };
        if game
            .state
            .roles
            .as_ref()
            .is_some_and(|r| !r.source_linked_effects.is_empty())
        {
            result.prepare_entry_projection();
        }
        result.set_purpose(result.purpose);
        result.set_cost_context(game.state.announcing.as_ref());
        result.contributors = game.contributor_requirement(goal);
        result.power_sensitive |= result.contributors.is_some();
        if let Some(a) = game.state.announcing.as_ref()
            && !a.additional_paid
            && a.additional_cost().is_some_and(|s| {
                evidence::threshold(s).is_some()
                    || matches!(
                        s.kind,
                        EffectChoiceKind::ExileGraveyardSymbols { .. }
                            | EffectChoiceKind::UntapCreatures(_)
                    )
                    || s.kind.counter_requirement(None).is_some()
            })
        {
            // Preserve exact additional-cost witnesses while nested mana
            // abilities consume fuel, including selected creature counters.
            result.set_payment_context(a);
        }
        if let Some(a) = game.state.announcing.as_ref()
            && goal
                .source
                .as_ref()
                .is_some_and(|(r, index, _, definition, slot, ..)| {
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .object
                        == *r
                        && a.item.kind == StackKind::ActivatedAbility { ability: *index }
                        && a.item
                            .source
                            .expect("cost announcement has object source")
                            .card
                            == *definition
                        && a.item.borrowed_slot == *slot
                })
            && (game.state.mana_announcement_stack.is_some()
                || a.mana_output
                    .as_ref()
                    .and_then(|o| o.resume.as_deref())
                    .is_some_and(|pending| game.guided_mana_goal(pending).is_some()))
        {
            result.set_funding_continuation(
                a,
                game.state
                    .mana_announcement_stack
                    .as_deref()
                    .map_or(&[][..], |frames| frames.as_slice()),
                game.state
                    .mana_lots
                    .as_deref()
                    .and_then(|m| m.announcement_quality.as_ref())
                    .filter(|(source, _)| {
                        *source
                            == a.item
                                .source
                                .expect("cost announcement has object source")
                                .object
                    })
                    .map(|(_, q)| q),
            );
        }
        result
    }
    fn reserved_costs_payable(&self, goal: &FundingGoal) -> bool {
        goal.source_sacrifice_payable(self)
            && goal.reserved_sacrifice_payable(self)
            && self
                .sacrifice_group
                .iter()
                .all(|r| !self.sacrifice_payment_prohibited(r.card))
            && self.cost_group.as_ref().is_none_or(|(spec, group)| {
                let kind = spec.kind.payment_kind();
                if kind.sacrifices_permanent_as_cost() {
                    group
                        .iter()
                        .all(|r| !self.sacrifice_payment_prohibited(r.card))
                } else if matches!(kind, EffectChoiceKind::ExileGraveyardRange { .. }) {
                    group
                        .iter()
                        .all(|r| !self.graveyard_exile_prohibited(r.card))
                } else {
                    true
                }
            })
    }
    fn obligations(&self, goal: &FundingGoal) -> bool {
        let source = goal
            .source
            .as_ref()
            .and_then(|(r, ..)| self.resources.iter().find(|s| s.id == r.card));
        let reserve = goal
            .reserve
            .and_then(|(r, _)| self.resources.iter().find(|s| s.id == r.card));
        (self.cast_costs.is_some()
            || self.cost_group.as_ref().is_none_or(|(spec, group)| {
                if matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                ) {
                    return additional_costs::named_exile_group_matches(self, spec.kind, group)
                        && goal.source.as_ref().is_some_and(|(source, ..)| {
                            group.iter().all(|&object| {
                                additional_costs::controlled_exile_group_candidate(
                                    self, goal.actor, *source, object, spec.kind,
                                )
                            })
                        });
                }
                if let EffectChoiceKind::ExileSourceAndNamed { name, .. } = spec.kind {
                    return goal.source.as_ref().is_some_and(|(source, ..)| {
                        group.iter().all(|&object| {
                            additional_costs::named_graveyard_exile_candidate(
                                self, goal.actor, *source, object, name,
                            )
                        })
                    });
                }
                if matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::ReturnSnowLands(_)
                ) {
                    return group.iter().all(|&object| {
                        additional_costs::snow_land_return_candidate(self, goal.actor, object)
                    });
                }
                group.iter().all(|r| {
                    let o = ability_world::CharacteristicWorld::object(self, r.card);
                    o.generation == r.generation
                        && (spec.kind.payment_kind() != EffectChoiceKind::DiscardLegendary
                            || ability_world::CharacteristicWorld::legendary(self, r.card))
                        && (spec.kind.payment_kind() != EffectChoiceKind::DiscardMatchingLegendary
                            || additional_costs::legendary_name_match(self, goal.actor, r.card))
                        && Game::additional_object_matches(
                            *spec,
                            goal.actor,
                            o,
                            goal.source.as_ref().is_some_and(|(source, ..)| source == r),
                            ability_world::CharacteristicWorld::kinds(self, r.card),
                            ability_world::CharacteristicWorld::mana_value(self, r.card),
                            || {
                                self.keywords(&Resource {
                                    id: r.card,
                                    attacking: self
                                        .game
                                        .state
                                        .attackers
                                        .iter()
                                        .any(|a| a.card == r.card),
                                    object: o.clone(),
                                })
                            },
                            ability_world::CharacteristicWorld::subtypes(self, r.card),
                            ability_world::CharacteristicWorld::name(self, r.card),
                            || ability_world::CharacteristicWorld::colors(self, r.card),
                            || ability_world::CharacteristicWorld::legendary(self, r.card),
                            || ability_world::CharacteristicWorld::suspected(self, r.card),
                        )
                })
            }))
            && self.sacrifice_group.iter().all(|r| {
                let o = ability_world::CharacteristicWorld::object(self, r.card);
                o.zone == Zone::Battlefield
                    && o.generation == r.generation
                    && o.controller == goal.actor
                    && o.is_token()
                    && ability_world::CharacteristicWorld::kinds(self, r.card) & 16 != 0
            })
            && self.game.state.announcing.as_ref().is_none_or(|a| {
                a.additional_group
                    .as_ref()
                    .filter(|_| {
                        a.additional_cost().is_some_and(|s| {
                            matches!(s.kind, EffectChoiceKind::SacrificeDifferentNames(_))
                        })
                    })
                    .is_none_or(|group| {
                        group.iter().all(|r| {
                            let o = ability_world::CharacteristicWorld::object(self, r.card);
                            o.zone == Zone::Battlefield
                                && o.generation == r.generation
                                && (a.additional_cost().is_some_and(|s| {
                                    matches!(s.kind, EffectChoiceKind::SacrificeDifferentNames(_))
                                }) || !o.tapped)
                                && o.controller == goal.actor
                        })
                    })
            })
            && goal.reserve.is_none_or(|(r, spec)| {
                (spec.kind.payment_kind() != EffectChoiceKind::ReturnUnblockedAttacker
                    || self.game.ninjutsu_attacker(goal.actor, r)
                        && ability_world::CharacteristicWorld::attacking(self, r.card))
                    && (spec.kind.payment_kind() != EffectChoiceKind::DiscardLegendary
                        || ability_world::CharacteristicWorld::legendary(self, r.card))
                    && (spec.kind.payment_kind() != EffectChoiceKind::DiscardMatchingLegendary
                        || additional_costs::legendary_name_match(self, goal.actor, r.card))
            })
            && reserve_obligations(self, goal, reserve.map(|r| &r.object), |_| {
                self.keywords(reserve.expect("reserved resource"))
            })
            && source_obligations(
                self,
                goal,
                source.map(|r| &r.object),
                source.map_or(CounterAmounts::default(), |r| {
                    ability_world::CharacteristicWorld::counter_amounts(self, r.id)
                }),
                source.map_or(0, |r| self.kinds(r)),
                self.life,
                self.payment_mana_life_increase,
                self.exhaust_source_reuse_authorized,
                self.source_use_independent,
            )
    }
    fn granted_subtypes(&self, id: CardId) -> GrantedSubtypes {
        ability_world::CharacteristicWorld::subtypes(self, id)
    }
    fn stat_value(&self, value: StatValue, source: &Resource) -> i128 {
        ability_world::CharacteristicWorld::value(self, value, source.id)
    }
    fn kinds(&self, r: &Resource) -> u16 {
        ability_world::CharacteristicWorld::kinds(self, r.id)
    }
    fn keywords(&self, target: &Resource) -> Keywords {
        if let Some(evaluation) = ability_evaluation::evaluate_if_needed(self) {
            return evaluation.result.objects[target.id as usize].keywords;
        }
        let mut keywords = ability_world::CharacteristicWorld::intrinsic_keywords(self, target.id)
            .union(target.object.gained_keywords)
            .union(ability_world::CharacteristicWorld::copied_keywords(
                self, target.id,
            ))
            .union(ability_world::CharacteristicWorld::counter_subtype_keywords(self, target.id))
            .union(ability_world::CharacteristicWorld::source_conditional_keywords(self, target.id))
            .union(ability_world::CharacteristicWorld::placement_history_keywords(self, target.id));
        if target.object.zone == Zone::Battlefield && self.kinds(target) & 1 != 0 {
            let reference = ObjectRef {
                card: target.id,
                generation: target.object.generation,
            };
            for source in &self.resources {
                if source.object.zone == Zone::Battlefield
                    && self.kinds(source) & 1 == 0
                    && source.object.attached_to == Some(reference)
                    && let Some(spec) = source.object.card.attachment_bonus()
                {
                    keywords = keywords.union(spec.keywords);
                    if source.object.controller == self.game.state.active {
                        keywords = keywords.union(source.object.card.attached_turn_keywords());
                    }
                }
            }
        }
        if target.object.zone == Zone::Battlefield {
            for source in &self.resources {
                if source.object.zone != Zone::Battlefield
                    && !(source.object.zone == Zone::Command && source.object.card.is_emblem())
                {
                    continue;
                }
                if self.kinds(target) & 1 != 0
                    && target.object.controller == source.object.controller
                {
                    for &(kind, grant) in source.object.card.counter_keyword_grants() {
                        if ability_world::CharacteristicWorld::counter_count(self, target.id, kind)
                            > 0
                        {
                            keywords = keywords.union(grant);
                        }
                    }
                }
                for group in ability_world::CharacteristicWorld::recipe(self, source.id)
                    .definition
                    .static_ability_groups()
                {
                    if !entry_modes::group_enabled(self, self.reference(source.id), group) {
                        continue;
                    }
                    for fragment in group.fragments {
                        match *fragment {
                            StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
                                other,
                                keywords: grant,
                                ..
                            } if self.controlled_transformed_matches(
                                self.reference(source.id), target.id, other,
                            ) => {
                                keywords = keywords.union(grant);
                            }
                            crate::cards::StaticAbilityFragment::ControlledPermanentKeywords {
                                kinds,
                                other,
                                keywords: grant,
                            } if target.object.controller == source.object.controller
                                && (!other || target.id != source.id)
                                && self.kinds(target) & kinds != 0 =>
                            {
                                keywords = keywords.union(grant)
                            }
                            StaticAbilityFragment::ControlledPermanentAllKindsKeywords {
                                kinds,
                                keywords: grant,
                            } if target.object.controller == source.object.controller
                                && self.kinds(target) & kinds == kinds =>
                            {
                                keywords = keywords.union(grant)
                            }
                            StaticAbilityFragment::ControlledPermanentAllKindsKeywordsAtSourceCounters {
                                kinds,
                                kind,
                                minimum,
                                keywords: grant,
                            } if target.object.controller == source.object.controller
                                && self.kinds(target) & kinds == kinds
                                && ability_world::CharacteristicWorld::counter_count(self, source.id, kind) >= minimum =>
                            {
                                keywords = keywords.union(grant)
                            }
                            StaticAbilityFragment::ControlledOtherCounteredCreatureKeywords(grant)
                                if target.object.controller == source.object.controller
                                    && target.id != source.id
                                    && self.kinds(target) & 1 != 0
                                    && ability_world::CharacteristicWorld::counter_amounts(self, target.id).has_any() =>
                            {
                                keywords = keywords.union(grant)
                            }
                            StaticAbilityFragment::ControlledSubtypeKeywords { .. }
                            | StaticAbilityFragment::ControlledSubtypeKeywordsOnYourTurn { .. }
                            | StaticAbilityFragment::ControlledKindAndSubtypeKeywords { .. }
                            | StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
                            | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                            | StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. } => {
                                if let Some(grant) = ability_evaluation::controlled_subtype_keywords(
                                    self, *fragment, self.reference(source.id), target.id,
                                ) {
                                    keywords = keywords.union(grant);
                                }
                            }
                            crate::cards::StaticAbilityFragment::GrantRiotToOtherControlledSubtype(subtype)
                                if target.object.controller == source.object.controller
                                    && target.id != source.id
                                    && ability_world::CharacteristicWorld::subtypes(self, target.id)
                                        .has(ability_world::CharacteristicWorld::definition(self, target.id), subtype) =>
                            {
                                keywords = keywords.union(Keywords::RIOT)
                            }
                            crate::cards::StaticAbilityFragment::ConditionalEquippedCreatureKeywords {
                                condition,
                                keywords: grant,
                            } if target.object.controller == source.object.controller
                                && self.kinds(target) & 1 != 0
                                && self.equipped(target.id)
                                && self.value(condition, source.id) != 0 =>
                            {
                                keywords = keywords.union(grant)
                            }
                            crate::cards::StaticAbilityFragment::ControlledEquippedCreatureKeywords(grant)
                                if target.object.controller == source.object.controller
                                    && self.kinds(target) & 1 != 0
                                    && self.equipped(target.id) =>
                            {
                                keywords = keywords.union(grant)
                            }
                            crate::cards::StaticAbilityFragment::ControlledTappedKeywords { other, keywords: grant } | crate::cards::StaticAbilityFragment::ControlledUntappedCreatureKeywords { other, keywords: grant } if target.object.controller == source.object.controller
                                && target.object.tapped == matches!(fragment, StaticAbilityFragment::ControlledTappedKeywords { .. })
                                && self.kinds(target) & 1 != 0
                                && (!other || target.id != source.id) =>
                            {
                                keywords = keywords.union(grant)
                            }
                            StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(grant)
                                if ability_world::CharacteristicWorld::other_controlled_legendary_creature(self, self.reference(source.id), target.id) => {
                                    keywords = keywords.union(grant);
                                }
                            StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords {
                                condition,
                                keywords: grant,
                            } if ability_world::CharacteristicWorld::other_tapped_legendary_creature_applies(
                                self,
                                self.reference(source.id),
                                target.id,
                                condition,
                            ) => {
                                keywords = keywords.union(grant);
                            }
                            crate::cards::StaticAbilityFragment::ControlledUntappedSubtypeKeywords {
                                subtype,
                                keywords: grant,
                            } if !target.object.tapped
                                && target.object.controller == source.object.controller
                                && ability_world::CharacteristicWorld::subtypes(self, target.id)
                                    .has(ability_world::CharacteristicWorld::definition(self, target.id), subtype) =>
                            {
                                keywords = keywords.union(grant)
                            }
                            crate::cards::StaticAbilityFragment::PlusOnePlacedKeywords {
                                filter,
                                keywords: grant,
                            } if self.placement_history_recipient(
                                self.reference(source.id),
                                filter,
                                target.id,
                            ) =>
                            {
                                keywords = keywords.union(grant)
                            }
                            crate::cards::StaticAbilityFragment::DeathBaronLord
                                if ability_world::CharacteristicWorld::death_baron_applies(
                                    self,
                                    ObjectRef {
                                        card: source.id,
                                        generation: source.object.generation,
                                    },
                                    target.id,
                                ) =>
                            {
                                keywords = keywords.union(Keywords::DEATHTOUCH)
                            }
                            crate::cards::StaticAbilityFragment::CounterKeywordOwnTurn(
                                kind,
                                grant,
                            ) if source.object.controller == self.active
                                && target.object.controller == source.object.controller
                                && self.kinds(target) & 1 != 0
                                && ability_world::CharacteristicWorld::counter_count(
                                    self, target.id, kind,
                                ) > 0 =>
                            {
                                keywords = keywords.union(grant)
                            }
                            _ => (),
                        }
                    }
                }
                for grant in source.object.card.keyword_grants() {
                    if grant
                        .condition
                        .is_none_or(|value| self.stat_value(value, source) != 0)
                        && (!grant.requires_life_gain
                            || self.life_gained[source.object.controller.index()] > 0)
                        && grant.matches_characteristics(
                            target.object.card,
                            target.object.is_token(),
                            self.kinds(target),
                            self.granted_subtypes(target.id),
                            target.object.controller == source.object.controller,
                            target.id == source.id
                                && target.object.generation == source.object.generation,
                            target.attacking,
                            source.object.controller == self.active,
                        )
                    {
                        keywords = keywords.union(grant.keywords);
                    }
                }
            }
        }
        keywords
    }
    fn guard_available(&self, guard: ActivationGuard, source: CardId, actor: Player) -> bool {
        match guard {
            ActivationGuard::OncePerIncarnation(guard) => {
                self.guard_available(*guard, source, actor)
            }
            ActivationGuard::AttachedToCreature => equipment::attached_to_creature(self, source),
            ActivationGuard::SourceLacksKeyword(keyword) => {
                !characteristic_query::CharacteristicQuery::in_world(self)
                    .keywords(source)
                    .contains(keyword)
            }
            ActivationGuard::SourceHasColor(color) => {
                CharacteristicWorld::colors(self, source) & (1 << color.index()) != 0
            }
            ActivationGuard::SourcePowerAtLeast(minimum) => {
                characteristic_query::CharacteristicQuery::in_world(self)
                    .stats(source)
                    .power
                    >= i128::from(minimum)
            }
            ActivationGuard::SourceCounterAtLeast { kind, minimum } => {
                ability_world::CharacteristicWorld::counter_count(self, source, kind) >= minimum
            }
            ActivationGuard::SourceCounterExactly { kind, amount } => {
                ability_world::CharacteristicWorld::counter_count(self, source, kind) == amount
            }
            ActivationGuard::ClassLevelExactly(level) => {
                ability_world::CharacteristicWorld::object(self, source).class_level == level
            }
            ActivationGuard::CastInstantSorceryThisTurn => {
                self.game.state.players[actor.index()].instant_sorcery_cast_this_turn > 0
            }
            ActivationGuard::Always => true,
            ActivationGuard::ScriedOrSurveilledThisTurn => {
                self.game.state.players[actor.index()].scried_or_surveilled_this_turn
            }
            ActivationGuard::ControlledNonSkeletonCreatureDiedThisTurn => {
                self.zone_change_turn_history
                    .controlled_non_skeleton_creature_died[actor.index()]
            }
            ActivationGuard::OpponentNoncombatDamageThisTurn => {
                self.damage_turn(actor.other()).received_noncombat
            }
            ActivationGuard::OpponentWasDealtLegendaryCombatDamageThisTurn => self
                .game
                .player_was_dealt_legendary_combat_damage(actor.other()),
            ActivationGuard::SourceSolved => case::is_solved(self, self.reference(source)),
            ActivationGuard::RevealChosenSecretCreatureType => {
                let object = self.reference(source);
                self.game
                    .secret_creature_type(
                        object,
                        self.object(source).card,
                        actor,
                        self.game.copy_ability_origin(object),
                    )
                    .is_some()
            }
            ActivationGuard::SourceAttackedThisTurn | ActivationGuard::Boast => self
                .game
                .state
                .attacked_this_turn
                .contains(&self.reference(source)),
            ActivationGuard::ControlCreatureToughnessAtLeast(minimum) => {
                activations::controls_tough_creature(self, actor, minimum)
            }
            ActivationGuard::StatAtLeast { value, minimum } => {
                self.game
                    .stat_value_in_world(self, value, self.reference(source), actor)
                    >= i128::from(minimum)
            }
            ActivationGuard::GraveyardCardsAtLeast { kind, minimum } => {
                activations::graveyard_cards_at_least(self, actor, kind, minimum)
            }
            ActivationGuard::SourceEnteredOrControlsBasicLand => {
                ability_world::CharacteristicWorld::entered_this_turn(self, self.reference(source))
                    || ability_world::CharacteristicWorld::controls_basic_land(self, actor)
            }
            guard @ (ActivationGuard::HandSizeAtLeast(_) | ActivationGuard::HandSizeEither(..)) => {
                let count = self
                    .game
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| {
                        let object =
                            ability_world::CharacteristicWorld::object(self, *id as CardId);
                        object.zone == Zone::Hand && object.owner == actor && object.is_card()
                    })
                    .count();
                guard.allows_hand_size(count)
            }
            ActivationGuard::LifeAboveStarting(extra) => {
                (if actor == self.actor {
                    self.life
                } else {
                    self.game.state.players[actor.index()].life
                }) >= STARTING_LIFE + i128::from(extra)
            }
            ActivationGuard::OwnTurn => self.active == actor,
            ActivationGuard::OwnTurnAfterGraveyardDeparture => {
                self.active == actor
                    && ability_world::CharacteristicWorld::card_left_graveyard(self, actor)
            }
            ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast { subtype, minimum } => {
                self.resources
                    .iter()
                    .filter(|r| {
                        r.object.zone == Zone::Battlefield
                            && r.object.controller == actor
                            && self.kinds(r) & 64 != 0
                            && self.granted_subtypes(r.id).has(r.object.card, subtype)
                    })
                    .fold(0u64, |sum, r| {
                        sum.saturating_add(ability_world::CharacteristicWorld::counter_count(
                            self,
                            r.id,
                            CounterKind::Loyalty,
                        ))
                    })
                    >= minimum
            }
            ActivationGuard::ControlColorsAtLeast(minimum) => {
                ability_world::controlled_colors(self, actor).count_ones() >= u32::from(minimum)
            }
            ActivationGuard::GraveyardSubtype(subtype) => {
                ability_world::graveyard_subtype(self, actor, subtype)
            }
            ActivationGuard::ControlLandsAtLeast(minimum) => {
                self.resources
                    .iter()
                    .filter(|r| {
                        r.object.zone == Zone::Battlefield
                            && r.object.controller == actor
                            && self.kinds(r) & 2 != 0
                    })
                    .count()
                    >= usize::from(minimum)
            }
            ActivationGuard::SubtypeEnteredUnderYourControl(types) => {
                self.game.subtype_entered_under_control(actor, types)
            }
            ActivationGuard::ControlSubtypeAny(_) => self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == actor
                    && guard
                        .subtypes()
                        .iter()
                        .any(|s| self.granted_subtypes(r.id).has(r.object.card, s))
            }),
        }
    }
    fn mana_activations(&self, id: CardId) -> impl Iterator<Item = FundingManaActivation> {
        let object = ability_world::CharacteristicWorld::object(self, id);
        object
            .card
            .activations()
            .iter()
            .enumerate()
            .filter(move |(index, ability)| {
                !object.card.self_granted_activation_template(*index as u16)
                    && !object.card.legacy_subtype_mana_activation(*index as u16)
                    && ability.mana_production().is_some()
                    && ability.source_zone() == object.zone
                    && if object.card.grants_activation(*index as u16) {
                        ability_world::CharacteristicWorld::source_activation_template_available(
                            self,
                            id,
                            *index as u16,
                        )
                    } else {
                        ability_world::CharacteristicWorld::printed_abilities_available(self, id)
                    }
            })
            .map(|(index, ability)| (index as u16, ability, None, None, None))
            .chain(
                borrowed_activations::abilities(self, id)
                    .into_iter()
                    .filter(|ability| ability.mana_production().is_some())
                    .map(|ability| (ability.ability, ability.rules(), Some(ability), None, None)),
            )
            .chain(
                self.game
                    .state
                    .self_granted_abilities
                    .as_deref()
                    .into_iter()
                    .flatten()
                    .filter(move |row| {
                        row.recipient == self.reference(id)
                            && row
                                .expires_turn
                                .is_none_or(|turn| turn == self.game.state.turn)
                            && characteristic_query::CharacteristicQuery::in_world(self)
                                .self_grant_available(row.recipient, row.timestamp)
                    })
                    .filter_map(|row| {
                        let ability = row.kind.activation()?;
                        let rules = row.granting_card.activation(ability);
                        rules.mana_production().map(|_| {
                            (
                                ability,
                                rules,
                                None,
                                Some((row.granting_card, row.timestamp)),
                                None,
                            )
                        })
                    }),
            )
            .chain(
                self.granted_mana_templates(id)
                    .into_iter()
                    .map(|(grant, index)| {
                        (
                            index,
                            grant.granting_card.activation(index),
                            None,
                            None,
                            Some(grant),
                        )
                    }),
            )
    }
    fn moves(&self, goal: &FundingGoal) -> Vec<FundingMove> {
        self.mana_moves(goal, false, Some(false))
    }
    fn deferred_moves(&self, goal: &FundingGoal) -> Vec<FundingMove> {
        self.mana_moves(goal, false, Some(true))
    }
    fn action_moves(&self, goal: &FundingGoal) -> Vec<FundingMove> {
        let moves = self.mana_moves(goal, true, None);
        // Do not search permutations of mana filters if no activation
        // can start the chain. Count even restricted mana for this bound.
        if moves.iter().any(|step| step.deferred_cost().is_some()) {
            let available = self.mana.into_iter().fold(0u128, u128::saturating_add);
            if !moves.iter().any(|step| match step.deferred_cost() {
                Some(cost) => {
                    available
                        >= u128::from(cost.generic)
                            + cost.colored.into_iter().map(u128::from).sum::<u128>()
                }
                // A zero-mana activation can still require evidence.
                None => self.can_fund_mana_ability(step),
            }) {
                return Vec::new();
            }
        }
        moves
    }
    fn can_fund_mana_ability(&self, step: &FundingMove) -> bool {
        !step.has_pending_cost() || self.visit_applied(step, &mut |_| true)
    }
    /// An action can have several funding witnesses. Show it once after a
    /// witness succeeds, then let payment choose among the viable allocations.
    fn visit_distinct_actions(
        &self,
        goal: &FundingGoal,
        mut viable: impl FnMut(&FundingMove) -> bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let mut offered = Vec::new();
        for step in self.action_moves(goal) {
            let grouped =
                step.external.is_some() || (step.payment != [0; 6] && !step.allocation.is_empty());
            let action = self.action(&step);
            if (grouped && offered.contains(&action)) || !viable(&step) {
                continue;
            }
            if grouped {
                offered.push(action.clone());
            }
            if emit(action) {
                return true;
            }
        }
        false
    }
    /// For a single spell, two intrinsic taps may leave interchangeable
    /// inventories. Compare their complete funding keys only after applying
    /// each real move, and keep the results local to this traversal.
    fn visit_spell_payment_moves(
        &self,
        goal: &FundingGoal,
        mut reachable: impl FnMut(&Self) -> bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if auto_tap::limits::active() {
            // SearchGame records the exact menu, but a witness may not
            // canonicalize and sort the entire inventory for each tap.
            return self.visit_distinct_actions(
                goal,
                |step| self.visit_applied_for(step, Some(goal), &mut reachable),
                emit,
            );
        }
        let standalone = goal.source.is_none()
            && goal.reserve.is_none()
            && matches!(self.purpose, mana_lots::Purpose::Spell(_))
            && self.continuation.is_none()
            && self.cast_costs.is_none()
            && self.entry_projection.is_none()
            && self.cost_group.is_none()
            && self.sacrifice_group.is_empty()
            && !self.power_sensitive
            && !self.has_contributions()
            && self.resources.len() >= 6;
        // Stacked grants still emit one concrete action per grantor in
        // traversal order. Only share a completed feasibility result after
        // a fully selected, cost-free tap has produced the very same world.
        let mut recipient = None;
        let mut repeated = false;
        let mut answers = std::collections::HashMap::new();
        let mut proven = HashSet::new();
        self.visit_distinct_actions(
            goal,
            |step| {
                // The indexed and deferred paths check the locked price too.
                // A fully paid conversion already lost its input by the time
                // the successor is built, which can hide the fixed inventory.
                if let Some(index) = step.ability
                    && step.borrowed.is_none()
                    && step.grantor.is_none()
                    && step.self_grant.is_none()
                    && !step.has_pending_cost()
                    && step.payment.into_iter().map(u128::from).sum::<u128>() >= 2
                    && self.resources[step.resource]
                        .object
                        .card
                        .activations()
                        .get(usize::from(index))
                        .is_some_and(Self::losing_filter)
                    && self.filter_input_deficit(
                        goal,
                        self.reference(self.resources[step.resource].id),
                        index,
                        step.production,
                    )
                {
                    return false;
                }
                let combination = step.ability.is_none()
                    && step.output.as_deref().is_some_and(|output| {
                        output.instance.ability == Card::GRANTED_TAP_MANA
                            && matches!(output.recipe, ManaProduction::Combination { .. })
                            && matches!(
                                output.choice,
                                Some(mana_output::ManaOutputChoice::Allocation(_))
                            )
                    });
                if combination && recipient != Some(step.resource) {
                    recipient = Some(step.resource);
                    answers.clear();
                    repeated = self
                        .granted_mana(self.resources[step.resource].id)
                        .iter()
                        .filter(|grant| {
                            !grant.sacrifice
                                && matches!(
                                    grant.production.base(),
                                    ManaProduction::Combination { .. }
                                )
                        })
                        .nth(1)
                        .is_some();
                }
                self.visit_applied_for(step, Some(goal), &mut |next| {
                    if combination
                        && repeated
                        && next.cast_costs.is_none()
                        && next.continuation.is_none()
                        && next.continuation_memo.is_none()
                        && next.continuation_memo_safe()
                    {
                        // Cycle keys may normalize excess spell-only mana.
                        // Preserve exact lots and per-color headroom as well.
                        let entry = answers.entry((next.mana, next.lots.clone(), next.key(goal)));
                        #[cfg(feature = "test-support")]
                        if matches!(entry, std::collections::hash_map::Entry::Occupied(_)) {
                            planner::TEST_GRANT_REUSES.set(planner::TEST_GRANT_REUSES.get() + 1);
                        }
                        return *entry.or_insert_with(|| reachable(next));
                    }
                    if !standalone
                        || step.ability.is_some()
                        || step.grantor.is_some()
                        || !self.resources[step.resource].object.card.is_basic_land()
                        || self.kinds(&self.resources[step.resource])
                            != self.resources[step.resource].object.card.kind_mask()
                    {
                        return reachable(next);
                    }
                    let key = next.key(goal);
                    if proven.contains(&key) {
                        return true;
                    }
                    if !reachable(next) {
                        return false;
                    }
                    proven.insert(key);
                    true
                })
            },
            emit,
        )
    }

    fn visit_tap_mana_cost_groups(
        &self,
        spec: AdditionalCost,
        source: ObjectRef,
        prefix: &[ObjectRef],
        excluded: impl Fn(ObjectRef) -> bool,
        emit: &mut dyn FnMut(&[ObjectRef]) -> bool,
    ) -> bool {
        let EffectChoiceKind::TapPermanents(amount) = spec.kind.payment_kind() else {
            unreachable!("mana tap group requires a tap cost")
        };
        self.visit_exact_mana_cost_groups(spec, source, amount as usize, prefix, excluded, emit)
    }
    fn visit_forage_mana_cost_groups(
        &self,
        source: ObjectRef,
        route: Option<ForageRoute>,
        prefix: &[ObjectRef],
        exclude_source: bool,
        emit: &mut dyn FnMut(ExternalManaCost) -> bool,
    ) -> bool {
        ForageRoute::MANA_COST_ROUTES.into_iter().any(|candidate| {
            if route.is_some_and(|route| route != candidate) {
                return false;
            }
            let (spec, count) = candidate.mana_cost().expect("forage mana cost");
            self.visit_exact_mana_cost_groups(
                spec,
                source,
                count,
                prefix,
                |object| exclude_source && object == source,
                &mut |objects| {
                    emit(ExternalManaCost {
                        selection: additional_costs::ManaCostObjects::from_slice(objects),
                        kind: spec.kind,
                        exact: true,
                    })
                },
            )
        })
    }
    fn visit_evidence_mana_cost_groups(
        &self,
        spec: AdditionalCost,
        source: ObjectRef,
        threshold: u64,
        prefix: &[ObjectRef],
        exact: bool,
        emit: &mut dyn FnMut(&[ObjectRef]) -> bool,
    ) -> bool {
        let weight =
            |object: ObjectRef| u128::from(self.object(object.card).card.fixed_mana_value());
        let mut total = 0;
        for (index, &object) in prefix.iter().enumerate() {
            if prefix[..index].contains(&object) || !self.cost_object(spec, object, source) {
                return false;
            }
            total += weight(object);
        }
        let required = u128::from(threshold);
        if total >= required && emit(prefix) {
            return true;
        }
        if exact {
            return false;
        }
        let mut candidates = self
            .resources
            .iter()
            .map(|resource| self.reference(resource.id))
            .filter(|object| !prefix.contains(object) && self.cost_object(spec, *object, source))
            .map(|object| (object, weight(object)))
            .collect::<Vec<_>>();
        // Try larger witnesses first. Additional exiles may change a later
        // obligation, so even a sufficient prefix can still be extended.
        candidates.sort_unstable_by_key(|&(object, value)| (std::cmp::Reverse(value), object));
        fn extend(
            group: &mut Vec<ObjectRef>,
            candidates: &[(ObjectRef, u128)],
            total: u128,
            mut available: u128,
            required: u128,
            emit: &mut dyn FnMut(&[ObjectRef]) -> bool,
        ) -> bool {
            for (index, &(object, value)) in candidates.iter().enumerate() {
                if total + available < required {
                    break;
                }
                available -= value;
                group.push(object);
                let total = total + value;
                let done = (total >= required && emit(group))
                    || extend(
                        group,
                        &candidates[index + 1..],
                        total,
                        available,
                        required,
                        emit,
                    );
                group.pop();
                if done {
                    return true;
                }
            }
            false
        }
        let available = candidates.iter().map(|&(_, value)| value).sum();
        extend(
            &mut prefix.to_vec(),
            &candidates,
            total,
            available,
            required,
            emit,
        )
    }

    fn visit_exact_mana_cost_groups(
        &self,
        spec: AdditionalCost,
        source: ObjectRef,
        amount: usize,
        prefix: &[ObjectRef],
        excluded: impl Fn(ObjectRef) -> bool,
        emit: &mut dyn FnMut(&[ObjectRef]) -> bool,
    ) -> bool {
        let eligible = |object| !excluded(object) && self.cost_object(spec, object, source);
        if amount == 0
            || prefix.len() > amount
            || prefix
                .iter()
                .enumerate()
                .any(|(index, &object)| prefix[..index].contains(&object) || !eligible(object))
        {
            return false;
        }
        if prefix.len() == amount {
            return emit(prefix);
        }
        let candidates = self
            .resources
            .iter()
            .map(|resource| self.reference(resource.id))
            .filter(|object| !prefix.contains(object) && eligible(*object))
            .collect::<Vec<_>>();
        fn visit_groups(
            group: &mut Vec<ObjectRef>,
            candidates: &[ObjectRef],
            left: usize,
            emit: &mut dyn FnMut(&[ObjectRef]) -> bool,
        ) -> bool {
            if left == 0 {
                return emit(group);
            }
            let Some(last) = candidates.len().checked_sub(left) else {
                return false;
            };
            for (index, &object) in candidates.iter().enumerate().take(last + 1) {
                group.push(object);
                let done = visit_groups(group, &candidates[index + 1..], left - 1, emit);
                group.pop();
                if done {
                    return true;
                }
            }
            false
        }
        visit_groups(
            &mut prefix.to_vec(),
            &candidates,
            amount - prefix.len(),
            emit,
        )
    }
    fn mana_moves(
        &self,
        goal: &FundingGoal,
        late_fixed: bool,
        deferred_only: Option<bool>,
    ) -> Vec<FundingMove> {
        self.mana_moves_for(goal, late_fixed, deferred_only, None, None)
    }

    fn mana_moves_for(
        &self,
        goal: &FundingGoal,
        late_fixed: bool,
        deferred_only: Option<bool>,
        only: Option<(usize, Option<ObjectRef>)>,
        proposed: Option<&Action>,
    ) -> Vec<FundingMove> {
        // Neither an actual payment nor a proposal may invent mana activations
        // when its final total is zero. Positive totals retain the window even
        // when later Convoke/Delve choices can pay them without spending mana.
        if !self.mana_window_open(goal) {
            return Vec::new();
        }
        let mut moves = Vec::new();
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let actual_active;
        let active_mana = if let Some(keys) = self.active_mana_keys.as_deref() {
            keys
        } else {
            actual_active = self.game.active_mana_activation_keys();
            &actual_active
        };
        // A grouped witness names its source and the proposed payment
        // object. Re-check both in this world without crossing every
        // partner with every possible output of every other source.
        let sources = only.map_or(0..self.resources.len(), |(i, _)| i..i + 1);
        let payment_object = only.and_then(|(_, object)| object);
        for resource in sources {
            let entry = &self.resources[resource];
            let object = &entry.object;
            if !(matches!(
                object.zone,
                Zone::Battlefield | Zone::Hand | Zone::Graveyard
            ) || (object.zone == Zone::Command && object.card.is_emblem()))
                || (if matches!(object.zone, Zone::Battlefield | Zone::Command) {
                    object.controller
                } else {
                    object.owner
                }) != goal.actor
            {
                continue;
            }
            if ability_world::CharacteristicWorld::activation_prohibited(self, goal.actor, entry.id)
            {
                continue;
            }
            let mana_activation_life_increase = self.mana_activation_life_increase(entry.id);
            if mana_activation_life_increase != 0
                && (i128::from(mana_activation_life_increase) > self.life
                    || !life_loss::cost_payment_allowed(
                        self,
                        life_loss::CostKind::ManaActivation,
                        i128::from(mana_activation_life_increase),
                    ))
            {
                continue;
            }
            let reserved_tap = goal.reserves_source_tap(self.reference(entry.id));
            if !reserved_tap
                && object.zone == Zone::Battlefield
                && !object.tapped
                && (self.kinds(entry) & 1 == 0
                    || !object.summoning_sick
                    || ability_world::CharacteristicWorld::activation_keywords(self, entry.id)
                        .contains(Keywords::HASTE))
            {
                for grant in query.mana_grants(entry.id) {
                    // A trace names a single grant. Do not materialize the
                    // alternatives of another (possibly combinatorial) grant.
                    if let Some(action) = proposed
                        && (!matches!(action, Action::TapGrantedMana { grantor, .. } if *grantor == grant.source)
                            || !auto_tap::deterministic_output(grant.production))
                    {
                        continue;
                    }
                    if auto_tap::limits::active()
                        && !auto_tap::deterministic_output(grant.production)
                    {
                        auto_tap::limits::hand_off();
                    }
                    let wait_for_sacrifice =
                        grant.sacrifice && self.sacrifice_payment_prohibited(entry.id);
                    let increase = self.named_activation_generic_increase(entry.id);
                    let index = if grant.sacrifice {
                        Card::GRANTED_SACRIFICE_MANA
                    } else {
                        Card::GRANTED_TAP_MANA
                    };
                    let key = mana_announcements::ManaActivationKey {
                        source: self.reference(entry.id),
                        definition: object.card,
                        ability: index,
                        borrowed_slot: None,
                        self_grant: None,
                        source_origin: self.ability_origin(entry.id),
                        grant: Some((
                            grant.source,
                            self.definition(grant.source.card),
                            self.ability_origin(grant.source.card),
                        )),
                    };
                    if active_mana.contains(&key) {
                        continue;
                    }
                    let purpose =
                        mana_lots::Purpose::Activation(mana_lots::Source::in_world(self, entry.id));
                    funding_cost_payments(
                        mana_lots::available(self.mana, &self.lots, purpose),
                        &self.lots,
                        purpose,
                        ActivationCost::ZERO,
                        if increase == 0 {
                            power_up::ActivationDiscounts::default()
                        } else {
                            self.controlled_activation_discounts(self.actor, entry.id, None)
                        },
                        increase,
                        0,
                        None,
                        wait_for_sacrifice,
                        |cost| cast_origins::PaymentRequirements::new(cost.colored, cost.generic),
                        |payment, deferred, symbols| {
                            if deferred_only.is_some_and(|only| only != deferred.is_some()) {
                                return;
                            }
                            funding_allocations(
                                self.game,
                                self.mana,
                                &self.lots,
                                purpose,
                                payment,
                                (deferred, symbols),
                                |allocation| {
                                    grant.production.visit_at_start_with_fixed_choice(
                                        self,
                                        entry.id,
                                        late_fixed
                                            && (grant.sacrifice
                                                || increase != 0
                                                || mana_activation_life_increase != 0),
                                        |production| {
                                            moves.push(FundingMove {
                                                resource,
                                                ability: (increase != 0
                                                    || mana_activation_life_increase != 0)
                                                    .then_some(index),
                                                mana_activation_life_increase,
                                                grantor: Some(grant.source),
                                                borrowed: None,
                                                self_grant: None,
                                                payment,
                                                counters: Counters::default(),
                                                production,
                                                quality: mana_lots::quality_from_world(
                                                    self,
                                                    grant.production,
                                                    entry.id,
                                                ),
                                                allocation: allocation.clone(),
                                                external: None,
                                                frozen: None,
                                                output: Some(Box::new({
                                                    let mut o = mana_output::ManaOutput::new(
                                                        self,
                                                        grant.production,
                                                        production,
                                                        key,
                                                        goal.actor,
                                                        mana_lots::quality_from_world(
                                                            self,
                                                            grant.production,
                                                            entry.id,
                                                        ),
                                                    );
                                                    o.deferred_cost = deferred;
                                                    o
                                                })),
                                            });
                                            false
                                        },
                                    );
                                },
                            );
                        },
                    );
                }
            }
            if !reserved_tap
                && proposed.is_none_or(|action| matches!(action, Action::TapMana { .. }))
                && object.zone == Zone::Battlefield
                && !object.tapped
                && (self.kinds(entry) & 1 == 0
                    || !object.summoning_sick
                    || self.activation_keywords(entry.id).contains(Keywords::HASTE))
                && let Some(color) = query.intrinsic_mana(entry.id)
                && ability_world::CharacteristicWorld::printed_abilities_available(self, entry.id)
            {
                let mut production = [0; 6];
                production[color] = 1;
                let index = Card::intrinsic_mana_activation_index(color);
                let increase = self.named_activation_generic_increase(entry.id);
                let key = mana_announcements::ManaActivationKey {
                    source: self.reference(entry.id),
                    definition: object.card,
                    ability: index,
                    borrowed_slot: None,
                    self_grant: None,
                    source_origin: self.ability_origin(entry.id),
                    grant: None,
                };
                if !active_mana.contains(&key) {
                    let purpose =
                        mana_lots::Purpose::Activation(mana_lots::Source::in_world(self, entry.id));
                    funding_cost_payments(
                        mana_lots::available(self.mana, &self.lots, purpose),
                        &self.lots,
                        purpose,
                        ActivationCost::ZERO,
                        if increase == 0 {
                            power_up::ActivationDiscounts::default()
                        } else {
                            self.controlled_activation_discounts(self.actor, entry.id, None)
                        },
                        increase,
                        0,
                        None,
                        false,
                        |cost| cast_origins::PaymentRequirements::new(cost.colored, cost.generic),
                        |payment, deferred, symbols| {
                            if deferred_only.is_some_and(|only| only != deferred.is_some()) {
                                return;
                            }
                            funding_allocations(
                                self.game,
                                self.mana,
                                &self.lots,
                                purpose,
                                payment,
                                (deferred, symbols),
                                |allocation| {
                                    moves.push(FundingMove {
                                        resource,
                                        ability: (increase != 0
                                            || mana_activation_life_increase != 0)
                                            .then_some(index),
                                        mana_activation_life_increase,
                                        grantor: None,
                                        borrowed: None,
                                        self_grant: None,
                                        payment,
                                        counters: Counters::default(),
                                        production,
                                        quality: mana_lots::quality_from_world(
                                            self,
                                            ManaProduction::Fixed(production),
                                            entry.id,
                                        ),
                                        allocation,
                                        external: None,
                                        frozen: None,
                                        output: deferred.map(|cost| {
                                            Box::new({
                                                let mut o = mana_output::ManaOutput::new(
                                                    self,
                                                    ManaProduction::Fixed(production),
                                                    production,
                                                    key,
                                                    goal.actor,
                                                    None,
                                                );
                                                o.deferred_cost = Some(cost);
                                                o
                                            })
                                        }),
                                    });
                                },
                            );
                        },
                    );
                }
            }
            for (index, ability, borrowed, self_grant, template) in self.mana_activations(entry.id)
            {
                if let Some(action) = proposed
                    && (!matches!(action, Action::ActivateMana { ability, .. } if *ability == index)
                        || borrowed.is_some()
                        || self_grant.is_some()
                        || template.is_some()
                        || ability.cost.additional.is_some()
                        || !ability.cost.tap
                        || !matches!(ability.program, [Instruction::AddMana(recipe)] if auto_tap::deterministic_output(*recipe)))
                {
                    continue;
                }
                let Some(recipe) = borrowed
                    .and_then(BorrowedDescriptor::mana_production)
                    .or_else(|| ability.mana_production())
                else {
                    continue;
                };
                if auto_tap::limits::active()
                    && (!auto_tap::deterministic_output(recipe)
                        || ability.cost.additional.is_some()
                        || ability.cost.remove.is_some()
                        || ability.cost.loyalty.is_some()
                        || ability.has_x_cost()
                        || borrowed.is_some()
                        || self_grant.is_some()
                        || template.is_some())
                {
                    auto_tap::limits::hand_off();
                }
                let definition = template.map_or_else(
                    || {
                        self_grant.map_or_else(
                            || borrowed.map_or(object.card, |row| row.definition),
                            |grant| grant.0,
                        )
                    },
                    |grant| grant.granting_card,
                );
                let origin = self.ability_origin(entry.id);
                let source = self.reference(entry.id);
                let grant = if let Some(attachment) = borrowed.and_then(|row| row.attachment) {
                    Some((
                        attachment.grantor,
                        attachment.granting_card,
                        attachment.origin,
                    ))
                } else if let Some(template) = template {
                    Some((
                        template.source,
                        definition,
                        self.provided_origin(template.source),
                    ))
                } else {
                    (borrowed.is_none()
                        && self_grant.is_none()
                        && self.source_activation_template_available(entry.id, index))
                    .then_some((source, object.card, origin))
                };
                let key = mana_announcements::ManaActivationKey {
                    source,
                    definition,
                    ability: index,
                    borrowed_slot: borrowed.map(|row| row.slot),
                    self_grant: self_grant.map(|grant| grant.1),
                    source_origin: template.map_or_else(
                        || self_grant.map(|grant| grant.1).or(origin),
                        |grant| self.provided_origin(grant.source),
                    ),
                    grant,
                };
                if active_mana.contains(&key) {
                    continue;
                }

                if (reserved_tap && ability.cost.tap)
                    || (mana_activation_life_increase != 0
                        && i128::from(ability.cost.life)
                            + i128::from(mana_activation_life_increase)
                            > self.life)
                    || !life_loss::activation_payment_allowed(
                        self,
                        ability,
                        ActivationCostRoute::Printed,
                        mana_activation_life_increase,
                    )
                    || (ability.cost.exile_self && self.graveyard_exile_prohibited(entry.id))
                {
                    continue;
                }
                // CR605.3c forbids recursively activating the same mana ability
                // before the enclosing activation has resolved.
                if active_mana.is_empty()
                    && goal.source.as_ref().is_some_and(
                        |(source, pending, _, pending_definition, slot, ..)| {
                            *pending_definition == definition
                                && *slot == borrowed.map(|a| a.slot)
                                && source.card == entry.id
                                && object.generation == source.generation
                                && *pending == index
                        },
                    )
                {
                    continue;
                }
                let mut readiness = *ability;
                if readiness.exhaust && exhaust::reuse_available(self, goal.actor) {
                    readiness.exhaust = false;
                }
                let mut ready_object = object.clone();
                if borrowed.is_some() || template.is_some() {
                    ready_object.used_abilities = 0;
                }
                if let Some((definition, timestamp)) = self_grant {
                    if self.self_grant_activation_used(
                        self.reference(entry.id),
                        timestamp,
                        definition,
                        index,
                        goal.actor,
                    ) {
                        continue;
                    }
                    ready_object.used_abilities = 0;
                }
                if borrowed
                    .is_some_and(|a| a.used && (a.once_per_turn || readiness.has_use_limit()))
                    || !self.guard_available(ability.guard, entry.id, goal.actor)
                    || !Game::object_activation_available_with_kinds(
                        self,
                        entry.id,
                        &ready_object,
                        ability_world::CharacteristicWorld::counter_amounts(self, entry.id),
                        self.kinds(entry),
                        self.life,
                        &readiness,
                        if borrowed.is_some() {
                            0
                        } else {
                            index as usize
                        },
                        goal.actor,
                        false,
                    )
                {
                    continue;
                }
                let external = if let Some(spec) = ability.cost.additional {
                    use additional_costs::ManaCostObjects;
                    let source = self.reference(entry.id);
                    let departs = ability.cost.sacrifice || ability.cost.exile_self;
                    let eligible = match spec.kind.payment_kind() {
                        EffectChoiceKind::CollectEvidence(threshold) => {
                            // Reject an impossible cost before expanding the
                            // output colors and nested mana payments.
                            if !self.may_collect_evidence(threshold) {
                                continue;
                            }
                            vec![ExternalManaCost::evidence(threshold, &[], false)]
                        }
                        EffectChoiceKind::Forage => {
                            let mut eligible = Vec::new();
                            self.visit_forage_mana_cost_groups(
                                source,
                                None,
                                &[],
                                departs,
                                &mut |cost| {
                                    eligible.push(cost);
                                    false
                                },
                            );
                            eligible
                        }
                        EffectChoiceKind::TapPermanents(_) => {
                            let mut eligible = Vec::new();
                            self.visit_tap_mana_cost_groups(
                                spec,
                                source,
                                payment_object.as_slice(),
                                |object| {
                                    goal.reserves_source_tap(object)
                                        || (ability.cost.tap || departs) && source == object
                                },
                                &mut |objects| {
                                    eligible.push(ExternalManaCost {
                                        selection: ManaCostObjects::from_slice(objects),
                                        kind: spec.kind,
                                        exact: true,
                                    });
                                    false
                                },
                            );
                            eligible
                        }
                        EffectChoiceKind::ExileGraveyard | EffectChoiceKind::Sacrifice => {
                            self.resources
                                .iter()
                                .filter_map(|resource| {
                                    let object = self.reference(resource.id);
                                    // A permanent cannot pay two separate departure costs.
                                    (payment_object.is_none_or(|wanted| object == wanted)
                                        && (!departs || object != source)
                                        && self.cost_object_with_query(
                                            spec,
                                            object,
                                            source,
                                            Some(&query),
                                        ))
                                    .then_some(
                                        ExternalManaCost {
                                            selection: ManaCostObjects::One(object),
                                            kind: spec.kind,
                                            exact: true,
                                        },
                                    )
                                })
                                .collect()
                        }
                        _ => continue,
                    };
                    if eligible.is_empty() {
                        continue;
                    }
                    Some(eligible)
                } else {
                    None
                };
                activations::counter_payments(
                    ability.cost,
                    ability_world::CharacteristicWorld::counter_amounts(self, entry.id),
                    |counters| {
                        let purpose = mana_lots::Purpose::Activation(mana_lots::Source {
                            card: object.card,
                            mana_value: ability_world::CharacteristicWorld::mana_value(
                                self, entry.id,
                            ),
                            foreign_stash: false,
                            cast_from_hand: false,
                            library_departure: None,
                            cast_from_exile: false,
                            opposing_ice_exile: false,
                            cast_from_own_graveyard: false,
                            disturbed: false,
                            spend_any_mana: false,
                            treasure_mana_only: false,
                            color_payment_source: None,
                            spend_any_color: false,
                            linked_mana_source: None,
                            activation_object: Some(self.reference(entry.id)),
                            activation_slot: borrowed.map(|row| row.slot),
                            on_battlefield: object.zone == Zone::Battlefield,
                            equip: ability.is_equip(),
                            // This branch funds a mana ability, which never advances a Class.
                            gains_class_level: false,
                            kinds: self.kinds(entry),
                            legendary: false,
                            kicked: false,
                            subtypes: ability_world::CharacteristicWorld::subtypes(self, entry.id),
                        });
                        let pool = mana_lots::available(self.mana, &self.lots, purpose);
                        let quality = mana_lots::quality_from_world(self, recipe, entry.id)
                            .map(|quality| quality.with_definition(definition));
                        funding_cost_payments(
                            pool,
                            &self.lots,
                            purpose,
                            ability.cost,
                            self.activation_generic_discount_for_actor(
                                goal.actor, entry.id, definition, index,
                            ),
                            self.named_activation_generic_increase(entry.id),
                            definition.activation_snow_cost(index),
                            self.activation_power_up_costs(source, definition, index)
                                .as_deref(),
                            ability.cost.sacrifice && self.sacrifice_payment_prohibited(entry.id),
                            |cost| {
                                cast_origins::activation_payment_cost(
                                    self,
                                    goal.actor,
                                    self.reference(entry.id),
                                    borrowed.map(|row| row.slot),
                                    cost,
                                )
                            },
                            |payment, deferred, symbols| {
                                if deferred_only.is_some_and(|only| only != deferred.is_some()) {
                                    return;
                                }
                                funding_allocations(
                                    self.game,
                                    self.mana,
                                    &self.lots,
                                    purpose,
                                    payment,
                                    (deferred, symbols),
                                    |allocation| {
                                        recipe.visit_at_start_with_fixed_choice(
                                            self,
                                            entry.id,
                                            late_fixed
                                                && matches!(
                                                    recipe.base(),
                                                    ManaProduction::Choice { .. }
                                                        | ManaProduction::Combination { .. }
                                                        | ManaProduction::DistinctColorPair { .. }
                                                        | ManaProduction::LinkedExileCardColor
                                                )
                                                && self.fixed_mana_choice_can_be_late(
                                                    entry.id, definition, index,
                                                ),
                                            |production| {
                                                let step = FundingMove {
                                                    resource,
                                                    ability: Some(index),
                                                    mana_activation_life_increase,
                                                    grantor: template.map(|grant| grant.source),
                                                    borrowed,
                                                    self_grant,
                                                    payment,
                                                    counters: counters.clone(),
                                                    production,
                                                    quality,
                                                    allocation: allocation.clone(),
                                                    external: None,
                                                    frozen: template.map(|_| {
                                                        Box::new(FrozenFundingActivation {
                                                            definition,
                                                            borrowed_slot: None,
                                                            began_as_artifact: self
                                                                .is_exact_artifact_permanent(
                                                                    source,
                                                                ),
                                                        })
                                                    }),
                                                    output: {
                                                        (deferred.is_some()
                                                            || !matches!(
                                                                recipe.base(),
                                                                ManaProduction::Fixed(_)
                                                            ))
                                                        .then(|| {
                                                            Box::new({
                                                                let mut o =
                                                                    mana_output::ManaOutput::new(
                                                                        self, recipe, production,
                                                                        key, goal.actor, quality,
                                                                    );
                                                                o.deferred_cost = deferred;
                                                                o
                                                            })
                                                        })
                                                    },
                                                };
                                                if let Some(eligible) = &external {
                                                    for external in eligible {
                                                        moves.push(FundingMove {
                                                            external: Some(external.clone()),
                                                            ..step.clone()
                                                        });
                                                    }
                                                } else {
                                                    moves.push(step);
                                                }
                                                false
                                            },
                                        );
                                    },
                                );
                            },
                        );
                        false
                    },
                );
            }
        }
        let priority = |step: &FundingMove| {
            std::cmp::Reverse(
                (0..6)
                    .map(|i| {
                        u128::from(goal.required[i])
                            .saturating_sub(self.mana[i])
                            .min(u128::from(step.production[i])) as u64
                    })
                    .sum::<u64>(),
            )
        };
        if !auto_tap::limits::active() {
            // Manual traversal tries the most useful outputs first.
            moves.sort_by_key(priority);
        } else if only.is_none() && !moves.is_sorted_by_key(priority) {
            // A named step needs no ordering. An evidence menu must retain
            // manual order. A stable partition suffices for unit outputs.
            let (mut needed, other): (Vec<_>, Vec<_>) =
                moves.into_iter().partition(|step| match priority(step).0 {
                    0 => false,
                    1 => true,
                    _ => auto_tap::limits::hand_off(),
                });
            needed.extend(other);
            return needed;
        }
        moves
    }
    fn refresh_enduring_projection(&mut self) {
        let acquired = storied::acquisitions(self);
        for (current, acquired) in self.enduring_story.iter_mut().zip(acquired) {
            *current |= acquired;
        }
    }
    fn refresh_control_projection(&mut self) {
        self.refresh_source_bound_copies();
        for row in continuous_control::controllers(self) {
            if let Some(resource) = self
                .resources
                .iter_mut()
                .find(|resource| resource.id == row.object.card)
                && resource.object.controller != row.controller
            {
                resource.object.controller = row.controller;
                resource.object.summoning_sick = true;
                resource.attacking = false;
                if let Some(projection) = &mut self.entry_projection {
                    projection.hand_size.end_linked(&[row.object]);
                }
            }
        }
        self.graveyard_borrowing = graveyard_borrowing::refreshed(self);
        self.borrowed_slots = borrowed_activations::refreshed_slots(self);
    }
    pub(super) fn prune_source_linked_projection(&mut self) {
        let retained: Vec<_> = self
            .roles()
            .into_iter()
            .flat_map(|r| &r.source_linked_effects)
            .filter(|row| source_linked_effects::active(self, row))
            .copied()
            .collect();
        if let Some(p) = &mut self.entry_projection {
            p.roles.source_linked_effects = retained;
        }
    }
    fn expire_projected_blighted_land(&mut self, recipient: ObjectRef) {
        if source_linked_effects::blighted_land_expired(self, recipient) {
            // Own the expired role before any later counter payment can add
            // a blight counter back to the same exact land.
            self.prepare_entry_projection();
            self.entry_projection
                .as_mut()
                .unwrap()
                .roles
                .forget_blighted_land(recipient);
            self.refresh_control_projection();
        }
    }
    fn expire_projected_basic_land_types(&mut self, recipient: ObjectRef, counters: &Counters) {
        if self.roles().is_some_and(|roles| {
            roles
                .basic_land_types
                .iter()
                .any(|row| row.expires_with(recipient, counters))
        }) {
            self.prepare_entry_projection();
            self.entry_projection
                .as_mut()
                .unwrap()
                .roles
                .basic_land_types
                .retain(|row| !row.expires_with(recipient, counters));
        }
    }
    fn freeze_projected_entry_copy_model(&mut self, id: CardId) {
        if next_entry_copies::rows(self).is_empty() {
            return;
        }
        let object = self.reference(id);
        if self.object(id).zone == Zone::Battlefield && next_entry_copies::watches(self, object) {
            let recipe = entry_copies::blueprint_in_world(self, id);
            self.prepare_entry_projection();
            next_entry_copies::freeze(
                &mut self.entry_projection.as_mut().unwrap().roles,
                object,
                recipe,
            );
        }
    }
    fn remember_payment_departure(&mut self, id: CardId) {
        let reference = self.reference(id);
        if let Some(p) = &mut self.entry_projection {
            p.hand_size.forget(reference);
            p.hand_size.end_linked(&[reference]);
        }
        let is_announcement_source = |item: &SpellView| {
            matches!(item.kind, StackKind::ActivatedAbility { .. })
                && item.source.is_some_and(|source| source.object == reference)
        };
        if self.payment_source != Some(reference)
            && !self.watched_sources.contains(&reference)
            && !self
                .game
                .state
                .announcing
                .as_ref()
                .is_some_and(|a| is_announcement_source(&a.item))
            && !self
                .game
                .state
                .mana_announcement_stack
                .as_deref()
                .is_some_and(|frames| {
                    frames
                        .iter()
                        .any(|frame| is_announcement_source(&frame.announcement.item))
                })
        {
            return;
        }
        if self
            .payment_departures
            .iter()
            .any(|departure| departure.object == reference)
        {
            return;
        }
        let amounts = CharacteristicWorld::counter_amounts(self, id);
        let departure = PaymentDeparture {
            object: reference,
            source: mana_lots::Source::in_world(self, id),
            power: self.power(id),
            counters: amounts.has_any().then(|| Rc::new(amounts.to_owned())),
        };
        self.payment_departures.push(departure);
        self.payment_departures
            .sort_by_key(|departure| (departure.object.card, departure.object.generation));
    }
    fn apply(
        &mut self,
        step: &FundingMove,
        preserve_departure_counters: bool,
        paid_life: Option<&Self>,
    ) -> (ManaTapBonus, Option<ObjectRef>) {
        for (lot, allocation) in self.lots.iter_mut().zip(&step.allocation) {
            for (held, paid) in lot.amounts.iter_mut().zip(allocation) {
                *held -= u128::from(*paid);
            }
        }
        self.lots.retain(|lot| lot.amounts != [0; 6]);
        for (pool, paid) in self.mana.iter_mut().zip(step.payment) {
            *pool -= u128::from(paid);
        }
        let id = self.resources[step.resource].id;
        let template_grant = step.template_grant();
        let sacrifice_grant = template_grant.is_none()
            && step.grantor.is_some_and(|source| {
                ability_world::CharacteristicWorld::granted_mana(self, id)
                    .iter()
                    .any(|g| g.source == source && g.sacrifice)
            });
        let artifact_activation = step.frozen.as_ref().map_or_else(
            || self.is_exact_artifact_permanent(self.reference(id)),
            |f| f.began_as_artifact,
        );
        let rules = step.ability.map(|index| {
            step.frozen.as_deref().map_or_else(
                || {
                    step.self_grant.map_or_else(
                        || {
                            step.borrowed.map_or_else(
                                || self.resources[step.resource].object.card.activation(index),
                                |a| a.rules(),
                            )
                        },
                        |g| g.0.activation(index),
                    )
                },
                |f| f.definition.activation(index),
            )
        });
        self.artifact_activated[self.actor.index()] |= artifact_activation;
        if rules.is_some_and(|rules| rules.exhaust) {
            self.exhaust_activated[self.actor.index()] = true;
        }
        let cost = rules.map(|rules| rules.cost);
        let life_cost = cost.map_or(0, |cost| i128::from(cost.life))
            + i128::from(step.mana_activation_life_increase);
        if let Some(paid) = paid_life {
            // Keep mana already spent and the activation history fixed before costs.
            let (mana, lots, artifact, exhaust) = (
                self.mana,
                std::mem::take(&mut self.lots),
                self.artifact_activated,
                self.exhaust_activated,
            );
            self.clone_from(paid);
            self.mana = mana;
            self.lots = lots;
            self.artifact_activated = artifact;
            self.exhaust_activated = exhaust;
        } else {
            self.pay_ordinary_projected_life(self.actor, life_cost);
        }
        if step.output.as_ref().is_some_and(|o| {
            self.reference(id) != o.instance.source
                || self.object(id).zone
                    != o.instance
                        .definition
                        .activation(o.instance.ability)
                        .source_zone()
        }) {
            return (ManaTapBonus::default(), None);
        }
        if let Some((definition, timestamp)) = step.self_grant
            && step.ability.is_some_and(|i| {
                let rules = definition.activation(i);
                rules.has_use_limit()
            })
        {
            self.self_grant_uses.push((self.reference(id), timestamp));
        }
        let object = &mut self.resources[step.resource].object;
        let mut departure = None;
        if let Some(index) = step.ability {
            let cost = cost.expect("activation cost");
            let borrowed = step.borrowed;
            if let Some(slot) = step.frozen.as_deref().and_then(|f| f.borrowed_slot) {
                self.borrowed_uses.push((
                    ObjectRef {
                        card: id,
                        generation: object.generation,
                    },
                    slot,
                ));
            } else if let Some(ability) = borrowed {
                self.borrowed_uses.push((ability.source, ability.slot));
            } else if step.self_grant.is_none() && template_grant.is_none() {
                object.used_abilities |= 1u64.checked_shl(u32::from(index)).unwrap_or(0);
            }
            let reference = ObjectRef {
                card: id,
                generation: object.generation,
            };
            let mut counters =
                live_counters::amounts(&self.named_counters, reference, object.counters).to_owned();
            let automatic_payment = rules
                .expect("activation rules")
                .all_source_counter_payment(&step.counters, CounterAmounts::from(&counters))
                .filter(|(_, amount)| *amount != 0)
                .map(|(kind, amount)| {
                    let mut payment = step.counters.clone();
                    payment.add(kind, amount);
                    payment
                });
            let payment = automatic_payment.as_ref().unwrap_or(&step.counters);
            counters.pay(payment);
            let paid = CounterAmounts::from(payment);
            if paid.named.is_some() && object.zone == Zone::Battlefield {
                self.zone_change_turn_history.removed_named_counters[object.controller.index()] |=
                    paid.named_mask();
            }
            object.counters = counters.hot();
            if !payment.is_empty() {
                self.expire_projected_basic_land_types(reference, &counters);
            }
            live_counters::set(&mut self.named_counters, reference, counters.into_named());
            if payment.get(CounterKind::Blight) != 0 {
                self.expire_projected_blighted_land(reference);
            }
            if cost.sacrifice || cost.exile_self || cost.discard {
                departure = Some(if cost.exile_self {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                });
            }
        } else if sacrifice_grant {
            departure = Some(Zone::Graveyard);
        }
        // Match the owned executor: counters and life are paid before the tap,
        // while the source is still in its current zone and incarnation.
        let pays_tap = cost.is_none_or(|c| c.tap);
        let tap_source = pays_tap.then(|| self.reference(id));
        let mut tap_bonus = ManaTapBonus::default();
        if pays_tap {
            tap_bonus = mana_tap_bonus::capture(self, self.actor, id);
            if CharacteristicWorld::object(self, id).zone == Zone::Battlefield
                && CharacteristicWorld::object(self, id).controller == self.actor
                && CharacteristicWorld::subtypes(self, id)
                    .has(CharacteristicWorld::object(self, id).card, "Mountain")
            {
                tap_bonus.fixed[3] = tap_bonus.fixed[3]
                    .checked_add(self.game.state.players[self.actor.index()].mountain_mana_bonus)
                    .capacity("mana representation exhausted");
            }
        }
        if pays_tap {
            self.resources[step.resource].object.tapped = true;
        }
        // Tap/counter costs are real prior states, even when the departure below
        // still needs replacement planning. Do not award from a tentative raw
        // destination in the preserve-departure path.
        self.refresh_enduring_projection();
        if let Some(destination) = departure {
            self.freeze_projected_entry_copy_model(id);
            if let Some(output) = &step.output
                && output.recipe.source_counter_kind().is_some()
                && !self.watched_sources.contains(&output.instance.source)
            {
                self.watched_sources.push(output.instance.source);
            }
            if preserve_departure_counters {
                self.resources[step.resource].object.zone = destination;
            } else {
                // The fast path has already ruled out replacements. Freeze
                // the paid source before updating histories or normalizing it.
                let before = self.reference(id);
                self.remember_payment_departure(id);
                let object = &self.resources[step.resource].object;
                if object.zone == Zone::Battlefield {
                    let controller = object.controller;
                    let kinds = CharacteristicWorld::kinds(self, id);
                    self.permanent_left_battlefield[controller.index()] = true;
                    self.zone_change_turn_history.record_battlefield_departure(
                        object.owner,
                        kinds,
                        destination,
                    );
                    if destination == Zone::Graveyard {
                        let counters = CharacteristicWorld::counter_amounts(self, id).named_mask();
                        self.zone_change_turn_history
                            .graveyard_permanent_named_counters |= counters;
                    }
                    self.void_active_this_turn |= kinds & 2 == 0;
                    if destination == Zone::Graveyard && kinds & 1 != 0 {
                        self.creatures_died = self
                            .creatures_died
                            .checked_add(1)
                            .capacity("virtual death history exhausted");
                        if !object.is_token() {
                            let count = &mut self.nontoken_creatures_died;
                            *count = count
                                .checked_add(1)
                                .capacity("virtual nontoken creature death history exhausted");
                        }
                        let deaths = &mut self.controlled_creatures_died[controller.index()];
                        *deaths = deaths
                            .checked_add(1)
                            .capacity("virtual controlled death history exhausted");
                        let subtypes = CharacteristicWorld::subtypes(self, id);
                        let definition = CharacteristicWorld::definition(self, id);
                        let name = CharacteristicWorld::name(self, id);
                        self.zone_change_turn_history.death_names.record(name);
                        self.non_zombie_creature_died |= !subtypes.has(definition, "Zombie");
                        self.zone_change_turn_history
                            .controlled_non_skeleton_creature_died[controller.index()] |=
                            !subtypes.has(definition, "Skeleton");
                    }
                    if kinds & 16 != 0 {
                        self.zone_change_turn_history
                            .record_artifact_cost_departure(controller, destination, destination);
                    }
                }
                self.project_resource_nonbattlefield_move(step.resource, before, destination, None);
            }
        }
        // visit_applied commits source and selected additional cost components
        // in executor order, refreshing eligibility and replacement facts between them.
        if !preserve_departure_counters {
            self.refresh_control_projection();
            self.prune_source_linked_projection();
            self.refresh_enduring_projection();
        }
        (tap_bonus, tap_source)
    }
    fn project_mana_color_change(&mut self, output: &mana_output::ManaOutput, production: Mana) {
        let source = output.instance.source;
        if matches!(
            output.recipe.base(),
            ManaProduction::AnyColorChangingSource(_)
        ) && self.reference(source.card) == source
            && self.object(source.card).zone == Zone::Battlefield
        {
            let colors = production
                .iter()
                .enumerate()
                .take(5)
                .fold(0, |mask, (i, n)| mask | if *n > 0 { 1 << i } else { 0 });
            if colors != 0 {
                self.prepare_entry_projection();
                let roles = &mut self.entry_projection.as_mut().unwrap().roles;
                let timestamp = roles.next_timestamp();
                roles.animations.push(AnimationView::color(
                    source,
                    timestamp,
                    colors,
                    Some(self.game.state.turn),
                ));
            }
        }
    }
    fn project_mana_time_removal(&mut self, source: ObjectRef) {
        if self.reference(source.card) != source
            || self.object(source.card).zone != Zone::Battlefield
        {
            return;
        }
        let amount = self.counter_amounts(source.card);
        if amount.get(CounterKind::Time) != 0 {
            let mut counters = amount.to_owned();
            counters.remove(CounterKind::Time, 1);
            let controller = self.object(source.card).controller;
            self.zone_change_turn_history.removed_named_counters[controller.index()] |=
                CounterKind::Time.history_bit();
            self.expire_projected_basic_land_types(source, &counters);
            live_counters::set(&mut self.named_counters, source, counters.into_named());
        }
    }
    fn add_funding_output(
        &mut self,
        step: &FundingMove,
        tap_bonus: &mana_tap_bonus::TapBonusOutput,
        production: Mana,
    ) {
        self.add_completed_mana(
            production,
            step.output.as_ref().map_or(step.quality, |o| o.quality),
        );
        self.add_funding_tap_bonus(tap_bonus);
        if let Some(output) = &step.output {
            self.project_mana_color_change(output, production);
        }
    }
    fn visit_mana_followup(
        mut self,
        followup: Option<(ObjectRef, ManaFollowup, Option<DamageSource>)>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        // Also used for a suspended mana ability and for unselected
        // actions in SearchGame. Damage, life and counter changes can
        // require an ordered series of replacement decisions.
        if followup.is_some() {
            auto_tap::limits::manual_only();
        }
        match followup {
            Some((source, ManaFollowup::DamageController(amount), last_known)) => {
                self.visit_mana_damage(source, last_known, amount, emit)
            }
            Some((_, ManaFollowup::GainLife(amount), _)) => {
                self.visit_projected_life_gains(&[(self.actor, amount)], emit)
            }
            Some((_, ManaFollowup::GainLifeIfControlsAny { filters, amount }, _)) => {
                if self.controls_any_permanent_matching(self.actor, filters) {
                    self.visit_projected_life_gains(&[(self.actor, u16::from(amount))], emit)
                } else {
                    emit(&self)
                }
            }
            Some((source, ManaFollowup::RemoveTime, _)) => {
                self.project_mana_time_removal(source);
                emit(&self)
            }
            Some((source, ManaFollowup::Place { kind, amount }, _)) => self
                .visit_mana_source_counter_placement(
                    source,
                    Some((kind, u64::from(amount))),
                    true,
                    emit,
                ),
            None => emit(&self),
        }
    }
    fn add_completed_mana(&mut self, production: Mana, quality: Option<mana_lots::Quality>) {
        for (pool, produced) in self.mana.iter_mut().zip(production) {
            *pool = pool
                .checked_add(u128::from(produced))
                .capacity("mana representation exhausted");
        }
        if let Some(quality) = quality {
            mana_lots::add_lot(&mut self.lots, quality, production.map(u128::from));
        }
    }
    fn add_funding_tap_bonus(&mut self, bonus: &mana_tap_bonus::TapBonusOutput) {
        if bonus.total != [0; 6] {
            self.add_completed_mana(bonus.total, None);
            for &(quality, mana) in &bonus.lots {
                mana_lots::add_lot(&mut self.lots, quality, mana.map(u128::from));
            }
        }
    }
    fn completed_mana_fits(&self, production: Mana, tap_bonus: Mana) -> bool {
        self.mana
            .into_iter()
            .zip(production)
            .zip(tap_bonus)
            .all(|((held, base), bonus)| {
                held.checked_add(u128::from(base) + u128::from(bonus))
                    .is_some_and(|total| total <= u128::from(u32::MAX))
            })
    }
    /// The ordinary fixed path adds to the already owned cost world directly.
    /// Dynamic choices keep a separate branch for every distinct concrete result.
    fn singleton_output(
        &self,
        step: &FundingMove,
        receipt: &mana_tap_bonus::ManaTapReceipt,
    ) -> Option<Mana> {
        let Some(output) = &step.output else {
            return Some(step.production);
        };
        if let Some(split) = output.unselected_split(self, output.source_amount) {
            let (min, max) = split.bounds(self.projected_mana_split_capacity(receipt))?;
            return (min == max).then(|| split.production(min));
        }
        let mut first = None;
        let mut multiple = false;
        output.visit(self, output.source_amount, |production| {
            if first.is_some_and(|one| one != production) {
                multiple = true;
                return true;
            }
            first = Some(production);
            false
        });
        if multiple { None } else { first }
    }
    fn visit_output(
        &self,
        step: &FundingMove,
        tap_bonus: &mana_tap_bonus::ManaTapReceipt,
        followup: Option<(ObjectRef, ManaFollowup, Option<DamageSource>)>,
        goal: Option<&FundingGoal>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let mut finish = |production| {
            let Some(replaced) = tap_bonus.replace_production(production) else {
                return false;
            };
            tap_bonus.visit(production, |bonus| {
                if !self.completed_mana_fits(replaced, bonus.total) {
                    return false;
                }
                let mut next = self.clone();
                next.add_funding_output(step, bonus, replaced);
                next.visit_mana_followup(followup, emit)
            })
        };
        if let Some(output) = &step.output {
            if let Some(split) = output.unselected_split(self, output.source_amount) {
                return self.visit_projected_mana_split(
                    split,
                    goal,
                    output.quality,
                    tap_bonus,
                    finish,
                );
            }
            output.visit(self, output.source_amount, finish)
        } else {
            finish(step.production)
        }
    }
    fn projected_mana_split_capacity(&self, receipt: &mana_tap_bonus::ManaTapReceipt) -> Mana {
        let available = self
            .mana
            .map(|pool| u32::MAX - pool.min(u128::from(u32::MAX)) as u32);
        receipt.unreplaced_capacity(available)
    }

    fn visit_projected_mana_split(
        &self,
        split: crate::cards::ManaSplit,
        goal: Option<&FundingGoal>,
        quality: Option<mana_lots::Quality>,
        tap_bonus: &mana_tap_bonus::ManaTapReceipt,
        mut finish: impl FnMut(Mana) -> bool,
    ) -> bool {
        let Some((min, max)) = split.bounds(self.projected_mana_split_capacity(tap_bonus)) else {
            return false;
        };
        if min != max {
            auto_tap::limits::manual_only();
        }
        if max - min < 64 {
            return (min..=max).any(|amount| finish(split.production(amount)));
        }
        let preferred = goal.map_or(min, |goal| {
            let first = split.first.index();
            let available = mana_lots::available(self.mana, &self.lots, self.live_mana_purpose());
            tap_bonus
                .unreplaced_required(
                    u128::from(goal.required[first]).saturating_sub(available[first]),
                )
                .clamp(u128::from(min), u128::from(max)) as u32
        });
        if finish(split.production(preferred)) {
            return true;
        }
        // The interval upper bound can add both component maxima for pruning.
        // Only exact allocations reach the actual feasibility continuation.
        let mut possible = |upper| {
            goal.is_none_or(|goal| {
                if tap_bonus.has_trigger_bonuses() {
                    return true;
                }
                let Some(replaced) = tap_bonus.replace_production(upper) else {
                    return true;
                };
                let mut optimistic = self.clone();
                optimistic.add_completed_mana(replaced, quality);
                optimistic.optimistic(goal)
            })
        };
        mana_output::visit_split_range(split, min, max, &mut possible, &mut |production| {
            production[split.first.index()] != preferred && finish(production)
        })
    }
    fn key(&self, goal: &FundingGoal) -> FundingKey {
        if auto_tap::limits::active() {
            // This key sorts every resource and is for manual search only.
            auto_tap::limits::hand_off();
        }
        // Attachment edges distinguish otherwise interchangeable mana sources.
        let linked = self
            .roles()
            .is_some_and(|r| !r.source_linked_effects.is_empty())
            || self.game.state.borrowed_links.is_some()
            || self
                .resources
                .iter()
                .any(|r| r.object.card.graveyard_activation_scope().is_some())
            || self.named_counters.is_some()
            || self.counter_placement_history.is_some()
            || self
                .resources
                .iter()
                .any(|r| r.object.attached_to.is_some());
        let mut resources: Vec<_> = self
            .resources
            .iter()
            .map(|r| ResourceKey {
                definition: r.object.card.index(),
                token: r.object.is_token(),
                card: r.object.is_card(),
                kinds: self.kinds(r),
                colors: ability_world::CharacteristicWorld::colors(self, r.id),
                protected: goal
                    .source
                    .as_ref()
                    .is_some_and(|(source, ..)| source.card == r.id),
                reserved: goal
                    .reserve
                    .is_some_and(|(reference, _)| reference.card == r.id)
                    || self
                        .sacrifice_group
                        .iter()
                        .any(|reference| reference.card == r.id)
                    || self.cost_group.as_ref().is_some_and(|(_, group)| {
                        group.iter().any(|reference| reference.card == r.id)
                    }),
                zone: r.object.zone as u8,
                tapped: r.object.tapped,
                sick: r.object.summoning_sick,
                // Ordinary basic lands remain interchangeable. Only immutable
                // guarded mana definitions need their entry history in this key;
                // borrowed/virtual-entry worlds already retain exact identities.
                entered: r.object.card.activations().iter().any(|ability| {
                    matches!(
                        ability.guard,
                        ActivationGuard::SourceEnteredOrControlsBasicLand
                            | ActivationGuard::StatAtLeast {
                                value: StatValue::SourceEnteredThisTurn,
                                ..
                            }
                    ) && ability.mana_production().is_some()
                }) && self.entered_this_turn(self.reference(r.id)),
                counters: r.object.counters,
                used: r.object.used_abilities,
                loyalty_usage: r.object.loyalty_usage,
                dealt_damage_this_incarnation: r.object.dealt_damage_this_incarnation,
                dealt_combat_damage_this_incarnation: r.object.dealt_combat_damage_this_incarnation,
                gained: r.object.gained_keywords,
                // Ownership still determines whose graveyard receives a sacrificed
                // resource; control determines who can use it before that move.
                owned: r.object.owner == goal.actor,
                controlled: r.object.controller == goal.actor,
                attacking: r.attacking,
                // Unattached, unmodified basic lands remain interchangeable even
                // when an unrelated Aura is present. Keep exact identities for
                // attachment participants, nonbasics and named-counter worlds.
                identity: (self.inheritance_possible || self.continuation_memo.as_ref().is_some_and(|memo| {
                    memo.contributors
                        || memo.exact.contains(&r.id)
                        || !r.object.card.is_basic_land()
                        || !r.object.card.activations().is_empty()
                        || self.kinds(r) != r.object.card.kind_mask()
                        || r.object.growth != Stats::default()
                        || r.object.gained_keywords != Keywords::NONE
                        || self
                            .borrowed_slots
                            .as_ref()
                            .is_some_and(|rows| rows.iter().any(|row| row.source.card == r.id))
                        || self.graveyard_borrowing.as_ref().is_some_and(|rows| {
                            rows.iter()
                                .any(|row| row.source.card == r.id || row.donor.card == r.id)
                        })
                }) || self.sacrifice_prohibition_source(r.id)
                    || zone_replacements::card_provides_prevention(r.object.card)
                    || {
                        #[cfg(feature = "test-support")]
                        {
                            zone_replacements::TEST_PREVENT_PROVIDER
                                .with(|p| p.get() == Some(self.reference(r.id)))
                        }
                        #[cfg(not(feature = "test-support"))]
                        {
                            false
                        }
                    }
                    || self.roles().is_some_and(|roles| {
                        roles
                            .source_linked_effects
                            .iter()
                            .any(|row| row.source.card == r.id || row.recipient.card == r.id)
                            // An animation can grant a creature subtype and hence
                            // a mana ability without changing the other key fields.
                            || roles.animations.iter().any(|row| row.object.card == r.id)
                            || roles
                                .resolved_ability_modifications
                                .iter()
                                .any(|row| row.recipient.card == r.id)
                            || roles
                                .basic_land_types
                                .iter()
                                .any(|row| row.recipient.card == r.id)
                            // The row remains a funding identity witness after
                            // both cards take on their new incarnations.
                            || roles
                                .melded_permanents
                                .iter()
                                .any(|row| row.object.card == r.id || row.entry.companion.card == r.id)
                            || roles.merged.as_ref().is_some_and(|rows| rows.iter().any(|row| {
                                row.components.iter().any(|part| part.object.card == r.id)
                            }))
                    })
                    || self.continuation.as_ref().is_some_and(|c| c.selects(r.id))
                    || self
                        .game
                        .plot_payment()
                        .is_some_and(|request| request.object.card == r.id)
                    || self.power_sensitive
                    || self
                        .game
                        .temporary_copy_row(self.game.object_ref(r.id))
                        .is_some()
                    || self
                        .entry_value(ObjectRef {
                            card: r.id,
                            generation: r.object.generation,
                        })
                        .is_some()
                    || self.entry_values().iter().any(|row| {
                        row.value == EntryChoiceValue::Object(self.reference(r.id))
                    })
                    || (linked
                        && (self.named_counters.is_some()
                            || !r.object.card.is_basic_land()
                            || self.kinds(r) != r.object.card.kind_mask()
                            || r.object.attached_to.is_some()
                            || self.attachment_sources().iter().any(|&source| {
                                let provider =
                                    ability_world::CharacteristicWorld::object(self, source);
                                provider.zone == Zone::Battlefield
                                    && provider.attached_to
                                        == Some(ObjectRef {
                                            card: r.id,
                                            generation: r.object.generation,
                                        })
                            }))))
                .then_some((r.id, r.object.generation)),
                attached: r.object.attached_to.map(|r| (r.card, r.generation)),
                attached_player: r.object.attached_to_player,
            })
            .collect();
        resources.sort_by_key(|r| {
            (
                (r.definition, r.token, r.card),
                (r.kinds, r.colors),
                (r.protected, r.reserved),
                r.zone,
                (r.tapped, r.entered),
                r.sick,
                [
                    r.counters.plus_one,
                    r.counters.minus_one,
                    r.counters.stun,
                    r.counters.loyalty,
                    r.counters.lore,
                ],
                r.used,
                r.gained,
                (
                    r.attacking,
                    r.dealt_damage_this_incarnation,
                    r.dealt_combat_damage_this_incarnation,
                ),
                (
                    r.owned,
                    r.controlled,
                    r.identity,
                    r.attached,
                    r.attached_player,
                ),
            )
        });
        // This deliberately narrow equivalence applies only to a standalone
        // payment with no nested or projected continuation. Spell-only lots
        // ineligible for this fixed purpose cannot fund the goal or any mana
        // activation. Normalize only the search key; owned pools, payment
        // allocations and observable mana remain exact.
        let inert_spell_lots = self.continuation.is_none()
            && self.cast_costs.is_none()
            && self.entry_projection.is_none()
            && self.game.state.exile_links.is_empty()
            && goal.source.is_none()
            && goal.reserve.is_none()
            && self.cost_group.is_none()
            && self.sacrifice_group.is_empty()
            && self.required_face_up.is_none()
            && !self.convoke;
        // Spell-only lots cannot pay any mana activation. In this standalone
        // search their only consumer is the fixed final payment, which spends
        // at most the total printed goal. Extra units of one quality and color
        // cannot change reachability. This is a demand-derived equivalence for
        // the key only; all actual pools and payment witnesses remain exact.
        let final_demand =
            goal.required.into_iter().map(u128::from).sum::<u128>() + u128::from(goal.generic);
        let mut key_mana = self.mana;
        let key_lots = self
            .game
            .funding_lot_key(&self.lots)
            .into_iter()
            .filter_map(|lot| {
                let spell_only = matches!(
                    lot.quality.restriction,
                    mana_lots::ManaRestrictionView::CastFromExile
                        | mana_lots::ManaRestrictionView::CastFromNonhand
                        | mana_lots::ManaRestrictionView::ArtifactSpell
                        | mana_lots::ManaRestrictionView::InstantSorcery
                        | mana_lots::ManaRestrictionView::InstantSorceryOrDisturb
                        | mana_lots::ManaRestrictionView::CastFromOwnGraveyard
                        | mana_lots::ManaRestrictionView::InstantSorceryOrKickedSpell
                        | mana_lots::ManaRestrictionView::KickedSpell
                        | mana_lots::ManaRestrictionView::NoncreatureSpell
                        | mana_lots::ManaRestrictionView::PlaneswalkerSpell
                        | mana_lots::ManaRestrictionView::SpellSubtype(_)
                        | mana_lots::ManaRestrictionView::CreatureSpell(_)
                );
                if !spell_only {
                    return Some(lot);
                }
                // A speculative mana ability can change which creature types
                // the spell has. Such a lot can become usable later in the search.
                let subtype_restricted = matches!(
                    lot.quality.restriction,
                    mana_lots::ManaRestrictionView::SpellSubtype(_)
                        | mana_lots::ManaRestrictionView::CreatureSpell(_)
                );
                if inert_spell_lots && !subtype_restricted && !lot.quality.eligible(self.purpose) {
                    for (pool, amount) in key_mana.iter_mut().zip(lot.amounts) {
                        *pool -= amount;
                    }
                    return None;
                }
                let Some(demand) = (if inert_spell_lots {
                    Some(final_demand)
                } else {
                    self.spell_lot_demand
                }) else {
                    return Some(lot);
                };
                let mut capped = lot;
                for (pool, amount) in key_mana.iter_mut().zip(&mut capped.amounts) {
                    let excess = amount.saturating_sub(demand);
                    *amount -= excess;
                    *pool -= excess;
                }
                capped
                    .amounts
                    .iter()
                    .any(|&amount| amount != 0)
                    .then_some(capped)
            })
            .collect();
        FundingKey {
            mana_window_open: self.mana_window_open(goal),
            enduring_story: self.enduring_story,
            exhaust_activated: self.exhaust_activated,
            artifact_activated: self.artifact_activated,
            permanent_left_battlefield: self.permanent_left_battlefield,
            void_active_this_turn: self.void_active_this_turn,
            day_night: self.day_night,
            payment_departures: self.payment_departures.clone(),
            resolved_ability_modifications: self
                .roles()
                .map_or_else(Vec::new, |r| r.resolved_ability_modifications.clone()),
            source_linked_effects: self
                .roles()
                .map_or_else(Vec::new, |r| r.source_linked_effects.clone()),
            histories: self
                .power_sensitive
                .then_some((self.creatures_died, self.other_life)),
            nontoken_creature_deaths: self.nontoken_creatures_died,
            graveyard_left: self.graveyard_left,
            food_sacrificed: self.food_sacrificed,
            zone_change_turn_history: self.zone_change_turn_history.clone(),
            plus_one_counter_recipients: self.plus_one_counter_recipients,
            controlled_creature_deaths: self.controlled_creatures_died,
            non_zombie_creature_died: self.non_zombie_creature_died,
            entries: self.entry_projection.as_ref().map(|p| EntryFundingKey {
                rng: p.rng.0,
                next_enchantment_creature_entry_counters: p
                    .roles
                    .next_enchantment_creature_entry_counters,
                remaining_damage_shields: p
                    .roles
                    .source_prevention
                    .as_ref()
                    .map_or_else(Vec::new, |s| s.shield_ids()),
                copy_origins: p.copy_origins.clone(),
                manifested: p.manifested.clone(),
                order: p.order.clone(),
                entered: p
                    .entered
                    .iter()
                    .map(|entry| (entry.object, entry.controller.index()))
                    .collect(),
                craft_materials: p.craft_materials.clone(),
                lands_entered: p.lands_entered,
                battle_protectors: p
                    .battle_protectors
                    .iter()
                    .map(|(object, player)| (*object, player.index()))
                    .collect(),
                values: p.entry_values.iter().map(|r| (r.object, r.value)).collect(),
                riot_haste: p
                    .roles
                    .keyword_effects
                    .iter()
                    .filter_map(|row| {
                        (row.origin == KeywordEffectOrigin::Riot
                            && self.reference(row.recipient.card) == row.recipient)
                            .then_some((row.recipient, row.timestamp))
                    })
                    .collect(),
                consumed: p.consumed.clone(),
            }),
            self_grant_uses: self.self_grant_uses.clone(),
            borrowed_uses: {
                let mut uses = self.borrowed_uses.clone();
                uses.sort_by_key(|(source, slot)| (source.card, source.generation, *slot));
                uses.dedup();
                uses
            },
            basic_land_types: self
                .roles()
                .map_or_else(Vec::new, |roles| roles.basic_land_types.clone()),
            borrowed_slots: self
                .borrowed_slots
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            graveyard_borrowing: self
                .graveyard_borrowing
                .as_ref()
                .map_or_else(Vec::new, |rows| rows.to_vec()),
            mana: key_mana,
            lots: key_lots,
            life: self.life,
            hidden_library_tops: self.hidden_library_tops,
            payment_libraries: self.life_replacement_possible.then(|| {
                [Player::P0, Player::P1].map(|player| {
                    self.game.state.players[player.index()]
                        .library
                        .iter()
                        .copied()
                        .filter(|&id| self.object(id).zone == Zone::Library)
                        .map(|id| self.reference(id))
                        .collect()
                })
            }),
            life_lost: self.life_lost,
            life_gained: self.life_gained,
            damage_history: self.damage_history.clone(),
            resources,
            named_counters: self.named_counters.clone(),
            counter_placement_history: self.counter_placement_history.clone(),
            keyword_counter_timestamps: {
                let mut rows = self.roles().map_or_else(Vec::new, |state| {
                    state
                        .keyword_effects
                        .iter()
                        .filter_map(|row| {
                            let KeywordEffectOrigin::Counter { kind } = row.origin else {
                                return None;
                            };
                            (self.reference(row.recipient.card) == row.recipient
                                && self.counter_count(row.recipient.card, kind) > 0)
                                .then_some((row.recipient, kind, row.timestamp))
                        })
                        .collect::<Vec<_>>()
                });
                rows.sort_by_key(|(object, kind, _)| (object.card, object.generation, *kind));
                rows
            },
        }
    }
    fn attached_to_opposing_permanent(&self, id: CardId) -> bool {
        self.object(id).attached_to.is_some_and(|recipient| {
            self.reference(recipient.card) == recipient
                && self.object(recipient.card).zone == Zone::Battlefield
                && self.object(recipient.card).controller != self.actor
        })
    }
    fn tap_mana_effects_upper(&self, fixed_control: bool) -> ([u128; 6], u128) {
        use crate::cards::StaticAbilityFragment::*;
        let mut bonus = [0u128; 6];
        let mut multiplicity = 1u128;
        let mut multiplier = 1u128;
        for &id in self.static_sources() {
            if self.object(id).zone != Zone::Battlefield {
                continue;
            }
            for fragment in self
                .definition(id)
                .static_ability_groups()
                .iter()
                .flat_map(|g| g.fragments)
                .chain(mana_tap_bonus::acquired_tap_mana_triggers(self, id))
                .chain(copied_triggers::tap_mana_triggers(self, id))
            {
                match *fragment {
                    ControlledBasicLandManaMultiplier(factor)
                    | ControlledTapManaMultiplier(factor)
                        if !fixed_control || self.object(id).controller == self.actor =>
                    {
                        multiplier = multiplier.saturating_mul(u128::from(factor.max(1)));
                    }
                    ControlledLandTapManaBonus(mana) | ControlledCreatureTapManaBonus(mana) => {
                        for (total, amount) in bonus.iter_mut().zip(mana) {
                            *total = total.saturating_add(u128::from(amount));
                        }
                    }
                    ControlledLandColorlessTapManaBonus
                    | ControlledPermanentColorlessTapManaBonus => {
                        // Conservatively allow any tap to make the required {C}.
                        bonus[5] = bonus[5].saturating_add(1);
                    }
                    AttachmentManaBonus(production) => {
                        // A fixed-control proof cannot tap an opposing land,
                        // even if the Aura itself belongs to the actor.
                        if fixed_control && self.attached_to_opposing_permanent(id) {
                            continue;
                        }
                        self.production_upper(production).visit(|mana| {
                            for (total, amount) in bonus.iter_mut().zip(mana) {
                                *total = total.saturating_add(u128::from(amount));
                            }
                            false
                        });
                    }
                    BasicLandTapManaBonus(amount) => {
                        for total in &mut bonus {
                            *total = total.saturating_add(u128::from(amount));
                        }
                    }
                    ControlledArtifactTokenTapManaBonus | ControlledNonlandTapManaBonus
                        if !fixed_control || self.object(id).controller == self.actor =>
                    {
                        for total in &mut bonus {
                            *total = total.saturating_add(1);
                        }
                    }
                    AdditionalTriggers { .. } => {
                        multiplicity = multiplicity.saturating_add(1);
                    }
                    _ => {}
                }
            }
        }
        bonus = bonus.map(|amount| amount.saturating_mul(multiplicity));
        bonus[3] = bonus[3].saturating_add(u128::from(
            self.game.state.players[self.actor.index()].mountain_mana_bonus,
        ));
        (bonus, multiplier)
    }

    fn potential_linked_tap_mana(&self, id: CardId) -> impl Iterator<Item = ManaProduction> + '_ {
        let recipient = self.reference(id);
        // A currently suppressed grant may become usable during funding.
        self.roles()
            .into_iter()
            .flat_map(|roles| &roles.source_linked_effects)
            .filter(move |row| row.recipient == recipient)
            .filter_map(|row| {
                if row.kind.grants_treasure_mana() {
                    Some(ManaProduction::any_color(1))
                } else {
                    row.kind.land_tap_production()
                }
            })
    }

    #[cfg(feature = "test-support")]
    fn total_mana_upper(&self) -> u128 {
        self.mana_upper_until(u128::MAX, self.tap_mana_effects_upper(false), false)
            .0
    }

    // Count even dormant reducers. Earlier payments might change whether
    // one applies to the next conversion.
    fn possible_activation_reducer(&self) -> bool {
        self.static_sources().iter().any(|&id| {
            self.definition(id)
                .static_ability_groups()
                .iter()
                .any(|group| {
                    group.fragments.iter().any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::ControlledActivationReduction { .. }
                                | StaticAbilityFragment::ArtifactTokenActivationReduction(_)
                        )
                    })
                })
        })
    }

    /// For closed funding paths, bound each source's alternative tap outputs once.
    /// Keep non-tap net gains and conservative grants additive before colors.
    /// A tap that requires another untapped permanent competes for that tap.
    /// Ignore guards, sickness and reservations. Convoke is overcounted
    /// alongside any mana the same creature might produce.
    /// All contributions are additive, so a threshold query can stop early.
    /// Also report whether the fixed-inventory paired-tap proof was used.
    fn mana_upper_until(
        &self,
        needed: u128,
        effects: ([u128; 6], u128),
        input_already_counted: bool,
    ) -> (u128, bool) {
        let mut total = self.mana.into_iter().fold(0u128, u128::saturating_add);
        // Bound each tap as though it could acquire basic-land characteristics
        // during funding. The exact event still checks the land and providers.
        let (tap_bonus, tap_factor) = effects;
        let tap_bonus = tap_bonus.into_iter().fold(0u128, u128::saturating_add);
        let scale_tap = |amount: u128| amount.saturating_mul(tap_factor);
        let mut paired = 0;
        let mut spare = 0;
        for resource in &self.resources {
            if total >= needed {
                break;
            }
            let object = &resource.object;
            if object.zone != Zone::Battlefield || object.controller != self.actor {
                continue;
            }
            // Intrinsic and printed tap abilities compete for this exact
            // source's single tap. Other grants below remain overestimates.
            let mut tap_upper = 0;
            let mut paired_upper = 0;
            if !object.tapped {
                for production in self.potential_linked_tap_mana(resource.id) {
                    let mut maximum = 0;
                    production.visit(|mana| {
                        maximum = maximum.max(mana.into_iter().map(u128::from).sum());
                        false
                    });
                    total = total.saturating_add(scale_tap(maximum));
                }
                // Overcount all possible tap sources; subtype may change during funding.
                total = total.saturating_add(tap_bonus);
                // Even a suppressed chosen basic type might become available.
                // It supplies another way to use this same tap.
                tap_upper = u128::from(
                    object.card.mana_color().is_some()
                        || self.kinds(resource) & 2 != 0
                        || object.card.static_ability_groups().iter().any(|group| {
                            group.fragments.iter().any(|fragment| {
                                matches!(
                                    fragment,
                                    StaticAbilityFragment::ChosenBasicLandType
                                        | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                                )
                            })
                        }),
                );
                // Other alternatives can only raise this source's maximum.
                let with_land = total.saturating_add(scale_tap(tap_upper));
                if with_land >= needed {
                    return (with_land, false);
                }
                if self.activation_tap_payment.is_some_and(|payment| {
                    payment.eligible(self, self.actor, self.reference(resource.id))
                }) || (self.convoke && self.kinds(resource) & 1 != 0)
                    || matches!(self.purpose, mana_lots::Purpose::Spell(spell) if improvise::potential(self, spell.card))
                {
                    total = total.saturating_add(1);
                }
            }
            if !object.tapped {
                for &source in self.attachment_sources() {
                    let provider = ability_world::CharacteristicWorld::object(self, source);
                    if provider.zone == Zone::Battlefield
                        && provider.attached_to
                            == Some(ObjectRef {
                                card: resource.id,
                                generation: object.generation,
                            })
                    {
                        for group in provider.card.static_ability_groups() {
                            for fragment in group.fragments {
                                if let Some(production) = fragment.attachment_mana() {
                                    let mut maximum = 0;
                                    self.production_upper(production).visit(|mana| {
                                        maximum =
                                            maximum.max(mana.into_iter().map(u128::from).sum());
                                        false
                                    });
                                    total = total.saturating_add(scale_tap(maximum));
                                }
                            }
                        }
                    }
                }
            }
            if !object.tapped {
                for production in self.potential_static_tap_mana() {
                    let mut maximum = 0;
                    self.production_upper(production).visit(|mana| {
                        maximum = maximum.max(mana.into_iter().map(u128::from).sum());
                        false
                    });
                    total = total.saturating_add(scale_tap(maximum));
                }
            }
            for (index, ability, borrowed, self_grant, template) in
                self.mana_activations(resource.id)
            {
                // Tapped objects cannot pay tap costs in this closed search.
                if (!object.tapped || !ability.cost.tap) && ability.mana_production().is_some() {
                    let production = self.production_upper(ability.mana_production().unwrap());
                    if ability.cost.tap {
                        // A one-mana conversion can fix a color without
                        // increasing quantity. Keep its actual move, any tap
                        // bonuses and every alternative tap on this permanent.
                        // The parent of a pending activation already charges
                        // the input separately, so retain gross output there.
                        if !input_already_counted
                            && tap_factor == 1
                            && ability.cost.generic > 0
                            && borrowed.is_none()
                            && self_grant.is_none()
                            && template.is_none()
                            && ability.guard == ActivationGuard::Always
                            && !ability.exhaust
                            && matches!(ability.program, [Instruction::AddMana(_)])
                            && self.unit_filter_needs_input(resource.id, index)
                            && !self.possible_activation_reducer()
                        {
                            continue;
                        }
                        // Keep the full output for uncertain or boosted taps.
                        let upper = if ability.cost.additional.is_some_and(|cost| {
                            matches!(
                                cost.kind.payment_kind(),
                                EffectChoiceKind::TapPermanents(1..)
                            )
                        }) {
                            &mut paired_upper
                        } else {
                            &mut tap_upper
                        };
                        production.visit(|mana| {
                            *upper = (*upper).max(mana.into_iter().map(u128::from).sum());
                            false
                        });
                        continue;
                    }
                    let definition = template.map_or_else(
                        || {
                            self_grant.map_or_else(
                                || borrowed.map_or(object.card, |a| a.definition),
                                |grant| grant.0,
                            )
                        },
                        |grant| grant.granting_card,
                    );
                    // Earlier mana payments can create or restore a live reduction.
                    // The upper bound must allow its largest possible generic discount.
                    let discount = if definition
                        .activation_generic_reductions(index)
                        .next()
                        .is_some()
                        || definition.activation_subtype_discount(index).is_some()
                        || definition.activation_counter_discount(index).is_some()
                        || definition.power_up_abilities().contains(&index)
                        // A controlled reducer can make the first conversion
                        // free. Exact moves check its floor and prior uses.
                        || (ability.cost.mana_options().any(|cost| cost.generic != 0)
                            && self.possible_activation_reducer())
                    {
                        u32::MAX
                    } else {
                        exhaust::generic_discount(self, resource.id, definition, index)
                    };
                    total = total.saturating_add(activation_gain_upper(
                        ability,
                        production,
                        ability_world::CharacteristicWorld::counter_amounts(self, resource.id),
                        if self.life_replacement_possible {
                            i128::MAX
                        } else {
                            self.life
                        },
                        discount,
                    ));
                }
            }
            if paired_upper > tap_upper {
                // Only the last unit needs a partner for this bound. The
                // remainder already covers every unassisted alternative.
                paired += 1;
                tap_upper = paired_upper - 1;
            } else if !object.tapped && tap_upper == 0 {
                spare += 1;
            }
            total = total.saturating_add(scale_tap(tap_upper));
        }
        // Only tighten the bound for fixed tap outputs. A linked grant,
        // discounted non-tap activation or change of control can supply mana
        // or partners outside this count. Keep the full estimate there.
        let fixed_pairs = paired > spare
            && total < needed
            && tap_bonus == 0
            && tap_factor == 1
            && self.fixed_tap_inventory();
        if fixed_pairs {
            paired = (linked_planner().paired_taps)(paired, spare);
        }
        (total.saturating_add(scale_tap(paired)), fixed_pairs)
    }

    fn fixed_tap_inventory(&self) -> bool {
        !self.tap_life_cost_can_be_replaced(true)
            && !self.has_contributions()
            && !returned_auras::has_rows(self)
            && self.fixed_payment_inventory(Self::fixed_tap_output)
    }

    // Life and self-sacrifice costs (e.g. on a Treasure) still spend this
    // source's one tap. Only admit fixed outputs and additional tap costs.
    fn fixed_tap_output(ability: &ActivatedAbility) -> bool {
        ability.source_zone() == Zone::Battlefield
            && ability.cost.tap
            && ability.cost.additional.is_none_or(|cost| {
                matches!(cost.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
            })
            && matches!(
                ability.program,
                [Instruction::AddMana(
                    ManaProduction::Fixed(_)
                        | ManaProduction::Choice { .. }
                        | ManaProduction::Combination { .. }
                )]
            )
    }
    // A removal provider may depart during funding and expose hidden printed
    // abilities. Count all possible production, ignoring guards and sickness;
    // each restriction we omit only raises this upper bound. No funding move
    // untaps a source, creates a permanent, restores counters or gains life.
    fn possible_color_upper(&self) -> [u128; 6] {
        let mut upper = self.mana;
        let (tap_bonus, tap_factor) = self.tap_mana_effects_upper(false);
        for resource in &self.resources {
            let object = &resource.object;
            if object.zone != Zone::Battlefield || object.controller != self.actor {
                continue;
            }
            if !object.tapped {
                for (total, amount) in upper.iter_mut().zip(tap_bonus) {
                    *total = total.saturating_add(amount);
                }
            }
            let mut add = |production: ManaProduction, uses: u128| {
                let production = self.production_upper(production);
                production.visit(|mana| {
                    for i in 0..6 {
                        upper[i] =
                            upper[i].saturating_add(uses.saturating_mul(u128::from(mana[i])));
                    }
                    false
                });
            };
            if !object.tapped {
                for production in self.potential_linked_tap_mana(resource.id) {
                    add(production, tap_factor);
                }
                if let Some(color) = object.card.mana_color() {
                    let mut mana = [0; 6];
                    mana[color] = 1;
                    add(ManaProduction::Fixed(mana), tap_factor);
                }
                // A land's subtype can change during funding. Overestimate all
                // five colors rather than pruning a reachable future grant.
                if self.kinds(resource) & 2 != 0 {
                    add(
                        ManaProduction::Choice {
                            mask: 31,
                            amount: 1,
                        },
                        tap_factor,
                    );
                }
                if object.card.static_ability_groups().iter().any(|group| {
                    group.fragments.iter().any(|fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::ChosenBasicLandType
                                | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                        )
                    })
                }) {
                    // Conservative upper bound: no legal branch can produce
                    // more than one, but its actual chosen type may be projected.
                    add(
                        ManaProduction::Choice {
                            mask: 31,
                            amount: 1,
                        },
                        tap_factor,
                    );
                }
                if self.convoke {
                    // A currently noncreature resource may regain creature type.
                    add(
                        ManaProduction::Choice {
                            mask: 31,
                            amount: 1,
                        },
                        1,
                    );
                }
                for &source in self.attachment_sources() {
                    let provider = ability_world::CharacteristicWorld::object(self, source);
                    if provider.zone != Zone::Battlefield
                        || provider.attached_to
                            != Some(ObjectRef {
                                card: resource.id,
                                generation: object.generation,
                            })
                    {
                        continue;
                    }
                    for group in provider.card.static_ability_groups() {
                        for fragment in group.fragments {
                            if let Some(production) = fragment.attachment_mana() {
                                add(production, tap_factor);
                            }
                        }
                    }
                }
            }
            if !object.tapped {
                for production in self.potential_static_tap_mana() {
                    add(production, tap_factor);
                }
            }
            for (_, ability, _, _, _) in self.mana_activations(resource.id) {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                let cost = ability.cost;
                if object.tapped && cost.tap {
                    continue;
                }
                let mut uses = if cost.tap || ability.has_use_limit() {
                    1
                } else {
                    u128::MAX
                };
                if cost.life > 0 && !self.life_replacement_possible {
                    uses = uses.min(self.life.max(0) as u128 / u128::from(cost.life));
                }
                if let Some((kind, amount)) = cost.remove
                    && amount > 0
                {
                    uses = uses.min(
                        ability_world::CharacteristicWorld::counter_amounts(self, resource.id)
                            .available(kind)
                            / u128::from(amount),
                    );
                }
                add(
                    production,
                    if cost.tap {
                        uses.saturating_mul(tap_factor)
                    } else {
                        uses
                    },
                );
            }
        }
        upper
    }
    /// Plain materialized copies may remain fixed during a tap-only search.
    /// Any temporary layer must be bound to its own exact live incarnation.
    fn fixed_copy_recipes(&self) -> bool {
        if !self.game.state.exile_links.is_empty() && !next_entry_copies::rows(self).is_empty() {
            return false;
        }
        let plain_live_copy = |reference: ObjectRef, recipe: CopyRecipe| {
            self.reference(reference.card) == reference
                && self.object(reference.card).zone == Zone::Battlefield
                && recipe == CopyRecipe::new(self.object(reference.card).card)
        };
        self.copy_recipes.as_ref().is_none_or(|rows| {
            rows.iter()
                .all(|row| plain_live_copy(row.object, row.recipe))
        }) && self
            .temporary_copy_rows_state()
            .as_ref()
            .is_none_or(|rows| {
                rows.iter().all(|row| {
                    row.layers.iter().all(|layer| {
                        layer.value.deadline.source() == Some(row.object)
                            && plain_live_copy(row.object, layer.value.recipe)
                    })
                })
            })
    }
    /// Bound each source's alternative taps once for quantity and independently
    /// for each color. A one-mana filter pays for its input out of that quantity.
    /// Dynamic sources, entries and characteristic changes fall back to
    /// exact search. These bounds never remove mana lots or payment choices.
    fn fixed_mana_cannot_pay(&self, goal: &FundingGoal) -> bool {
        self.fixed_taps_cannot_pay(goal, &[])
    }

    fn has_graveyard_borrower(&self) -> bool {
        self.resources
            .iter()
            .any(|r| r.object.card.graveyard_activation_scope().is_some())
    }

    // A conversion without a tap must lose at least one mana per use.
    // Check reductions separately in unit_filter, including dormant abilities.
    fn losing_filter(a: &ActivatedAbility) -> bool {
        a.origin == ActivationOrigin::Battlefield
            && a.cost.generic >= 2
            && a.cost
                == (ActivationCost {
                    generic: a.cost.generic,
                    mana_component: true,
                    ..ActivationCost::ZERO
                })
            && matches!(
                a.program,
                [Instruction::AddMana(ManaProduction::Choice {
                    amount: 1,
                    ..
                })]
            )
    }

    fn tap_or_filter(a: &ActivatedAbility) -> bool {
        Self::only_tap_mana(a) || Self::losing_filter(a)
    }

    // A source-bound control or removal effect cannot end just because a
    // producer taps. Require an unchanged battlefield and no route that can
    // remove a permanent, including a suppressed or borrowed mana ability.
    fn stationary_mana_sources(&self, goal: &FundingGoal) -> bool {
        let state = &self.game.state;
        let standalone = matches!(self.purpose, mana_lots::Purpose::Spell(_))
            && goal.source.is_none()
            || matches!(self.purpose, mana_lots::Purpose::Activation(_))
                && goal.source.is_some()
                && self.entry_projection.is_none()
                && self
                    .roles()
                    .is_none_or(|r| r.source_linked_effects.is_empty());
        standalone
            && self.cast_costs.is_none()
            && !self.has_contributions()
            && self.payment_departures.is_empty()
            // A fixed change of control lasts through this window. Leave
            // attachment-dependent control to the exact controller projection.
            && self.controls().is_none_or(|c| c.effects.iter().all(|row| row.attachment.is_none()))
            && self.roles().is_none_or(|r| r.source_linked_effects.iter().all(|row| {
                matches!(row.kind, SourceLinkedEffectKind::ControlWithoutAbilitiesOrCombat
                    | SourceLinkedEffectKind::RemoveAbilities)
                    && source_linked_effects::active(self, row)
            }))
            // Source links create a projection even before the first move.
            // Keep actual entries and other projected changes on exact search.
            && self.entry_projection.as_deref().is_none_or(|p| {
                !p.roles.source_linked_effects.is_empty()
                    && p.entered.is_empty()
                    && p.consumed.is_empty()
                    && state.roles.as_deref() == Some(&p.roles)
                    && self.resources.iter().all(|r| r.object == state.objects[r.id as usize])
            })
            && self.fixed_payment_routes(Self::tap_or_filter)
    }

    // Only count a filter input when every route to its one mana costs at
    // least one. The fixed-world checks below exclude external reducers.
    fn unit_filter(&self, id: CardId, index: u16) -> bool {
        Self::tap_or_filter(self.object(id).card.activation(index))
            && self.unit_filter_needs_input(id, index)
    }

    fn unit_filter_needs_input(&self, id: CardId, index: u16) -> bool {
        let card = self.object(id).card;
        let ability = card.activation(index);
        let cost = ability.cost;
        cost.mana_component
            && cost.generic > 0
            && cost.alternatives.is_empty()
            && matches!(
                ability.mana_production(),
                Some(ManaProduction::Choice { amount: 1, .. })
            )
            && self.no_activation_discount(id, index)
    }

    // A one-for-one conversion must have a guaranteed input cost. Even
    // a currently suppressed reduction could invalidate that proof.
    fn no_activation_discount(&self, id: CardId, index: u16) -> bool {
        let card = self.object(id).card;
        card.activation_generic_reductions(index).next().is_none()
            && card.activation_counter_discount(index).is_none()
            && card.activation_subtype_discount(index).is_none()
            && !card.power_up_abilities().contains(&index)
            && self.activation_generic_discount_for_actor(self.actor, id, card, index)
                == power_up::ActivationDiscounts::default()
    }

    fn needs_stationary_source_check(&self) -> bool {
        self.entry_projection.is_some()
            || self.controls().is_some()
            || self.roles().is_some_and(|r| {
                !r.source_linked_effects.is_empty() || !r.ability_removal_sources.is_empty()
            })
    }

    // Shared preconditions for reasoning about the supply before tapping.
    // Each caller separately checks every permitted way to pay an activation.
    fn dynamic_tap_context(&self, goal: &FundingGoal) -> bool {
        let purpose = self.payment_purpose(goal);
        let convoke = self.convoke_available();
        let tap_payment = self.activation_tap_payment;
        let needs_web_return = self
            .cast_costs
            .as_deref()
            .is_some_and(CostContext::needs_web_return);
        !matches!(
            purpose,
            mana_lots::Purpose::Activation(_) | mana_lots::Purpose::Spell(_)
        ) || goal.reserve.is_some()
            || self.continuation.is_some()
            || !self.fixed_mana_costs(goal)
            || self.cost_group.is_some()
            || !self.sacrifice_group.is_empty()
            || self.required_face_up.is_some()
            || self.improvise_available()
            || self.delve_available()
            || (tap_payment.is_some() && (convoke || needs_web_return))
            || (convoke && self.cast_costs.is_some())
            || self
                .game
                .state
                .exile_links
                .iter()
                .any(|link| self.fixed_mana_link_can_return(goal, link.source))
            // Craft can remove an Aura and restore its recipient's colors or
            // intrinsic mana. Retain exact search for attached cost worlds.
            || (self
                .cast_costs
                .as_deref()
                .is_some_and(CostContext::crafts_permanents)
                && !self.attachment_sources().is_empty())
            || self.game.state.borrowed_links.is_some()
            || self.game.state.graveyard_borrowing.is_some()
            || self.game.state.borrowed_slots.is_some()
            || self.game.state.activation_observers.is_some()
            || self.game.state.temporary_abilities.is_some()
            || self.game.state.self_granted_abilities.is_some()
            || self.game.state.temporary_controls.is_some()
            || !self.fixed_copy_recipes()
            || self.game.state.crew.is_some()
            || !self.game.state.tap_sources.is_empty()
            || self.tap_mana_effects_upper(true) != ([0; 6], 1)
            || matches!(purpose, mana_lots::Purpose::Spell(spell)
                if spell.spend_any_mana || spell.spend_any_color || spell.color_payment_source.is_some() || spell.linked_mana_source.is_some())
            // Reject other effects whose recipients or duration could
            // change as sources tap during this payment.
            || self.roles().is_some_and(|r| {
                !r.basic_land_types.is_empty()
                    || !r.creature_types.is_empty()
                    || r.animations.iter().any(|row| row.while_source_tapped.is_some())
                    || !r.live_static.is_empty()
            })
    }

    fn fixed_tap_characteristics(&self, id: CardId) -> bool {
        self.fixed_tap_characteristics_with_sources(id, false)
    }

    fn fixed_tap_characteristics_with_sources(&self, id: CardId, check_sources: bool) -> bool {
        use crate::cards::ReplacementSpec;
        let object = self.object(id);
        !(object.card.borrows_activations()
            || object.card.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    match fragment {
                        // These groups cannot add mana routes. The
                        // admitted bounds do not depend on changing stats,
                        // and this window has no land play or phase change.
                        StaticAbilityFragment::RemoveAttachedAbilities
                        | StaticAbilityFragment::AttachedSubtype(_)
                        | StaticAbilityFragment::AttachedCharacteristics(_)
                            if check_sources =>
                        {
                            false
                        }
                        StaticAbilityFragment::ControlledPermanentKeywords { keywords, .. }
                            if *keywords == Keywords::HEXPROOF =>
                        {
                            false
                        }
                        // These predicates only restrict the choice of blockers.
                        // Reading power, keywords or subtypes in combat cannot
                        // change a mana source during payment.
                        StaticAbilityFragment::CannotBeBlockedIfSourcePowerAtMost(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithLessPower
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(_)
                        | StaticAbilityFragment::AttachedCannotBeBlockedByPowerAtLeast(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithKeyword(_)
                        | StaticAbilityFragment::CannotBeBlockedByNamelessCreatures
                        | StaticAbilityFragment::CannotBeBlockedByEnchantedOrEnchantmentCreatures
                        | StaticAbilityFragment::CannotBeBlockedByArtifactCreatures
                        | StaticAbilityFragment::CannotBeBlockedBySubtype(_)
                        | StaticAbilityFragment::CanOnlyBlockOrBeBlockedBySubtype(_)
                        | StaticAbilityFragment::CanBlockOnlyFlying
                        | StaticAbilityFragment::ControlledSubtypeCannotBeBlockedByKeyword { .. }
                        | StaticAbilityFragment::ControlledSubtypeCannotBeBlockedBySubtype { .. }
                        | StaticAbilityFragment::ControlledSubtypesBlockedOnlyByGroup(_)
                        | StaticAbilityFragment::SubtypeCannotBeBlockedBySubtype { .. }
                        | StaticAbilityFragment::ControlledCreaturesCannotBeBlockedByPower { .. }
                        | StaticAbilityFragment::ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(_)
                        | StaticAbilityFragment::ControlledCreaturesWithPowerAtLeastMaxOneBlocker(_) => false,
                        StaticAbilityFragment::ControlledPermanentWard { .. }
                        | StaticAbilityFragment::LookAtLibraryTop
                        | StaticAbilityFragment::CastFromLibraryTop(_)
                        | StaticAbilityFragment::GrantGraveyardJumpStartForColorCount(_)
                        | StaticAbilityFragment::IntrinsicKeywords(_)
                        | StaticAbilityFragment::ChosenModifier(_)
                        | StaticAbilityFragment::DynamicStats(..)
                        | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                        | StaticAbilityFragment::Changeling
                        | StaticAbilityFragment::AttachmentStats(_)
                        | StaticAbilityFragment::AttachmentStatsBySourceStat { .. }
                        | StaticAbilityFragment::AttachmentKeywords(_)
                        | StaticAbilityFragment::NoMaximumHandSize
                        | StaticAbilityFragment::AttachmentTrigger(_)
                        | StaticAbilityFragment::HarnessedTrigger(_)
                        | StaticAbilityFragment::OpponentEntryTapped(..)
                        | StaticAbilityFragment::ColoredLegendaryWebSlinging(_)
                        | StaticAbilityFragment::AttachedChosenColor
                        | StaticAbilityFragment::AttachedAllCreatureTypes
                        | StaticAbilityFragment::AdditionalLandPlays(_)
                        | StaticAbilityFragment::PlayLandFromGraveyard
                        | StaticAbilityFragment::StartYourEngines
                        | StaticAbilityFragment::SourceMaxSpeedActivation(_)
                        | StaticAbilityFragment::StaticModifier(..)
                        | StaticAbilityFragment::ScalingModifier(..)
                        | StaticAbilityFragment::ControlledCreatureScaling { .. }
                        | StaticAbilityFragment::ControlledCreatureRecipientScaling { .. }
                        | StaticAbilityFragment::AttachedUntap(_)
                        | StaticAbilityFragment::CostReduction(..)
                        | StaticAbilityFragment::Replacement(
                            _,
                            ReplacementSpec::ControlledDamageToOpponentPlusSourceCounters(_),
                        )
                        | StaticAbilityFragment::ChosenBasicLandType
                        | StaticAbilityFragment::ChosenBasicLandTypeInAddition => false,
                        StaticAbilityFragment::AttachmentManaBonus(_)
                        | StaticAbilityFragment::AttachmentSacrificeMana(_) => {
                            !self.attached_to_opposing_permanent(id)
                        }
                        StaticAbilityFragment::LandMana { .. }
                        | StaticAbilityFragment::ControlledPermanentTapMana { .. }
                        | StaticAbilityFragment::ControlledTokenTapMana { .. }
                        | StaticAbilityFragment::ControlledSubtypeTapMana { .. }
                        | StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. }
                        | StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. }
                        | StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_)
                        | StaticAbilityFragment::OtherControlledPermanentTapMana(_)
                        | StaticAbilityFragment::AttachmentMana(_)
                        | StaticAbilityFragment::AttachmentCreatureMana(_)
                        | StaticAbilityFragment::AttachmentLandMana(_) => false,
                        _ => true,
                    }
                })
            }))
    }

    fn fixed_taps_cannot_pay(
        &self,
        goal: &FundingGoal,
        committed: &[(ObjectRef, u16, Mana)],
    ) -> bool {
        let purpose = self.payment_purpose(goal);
        let convoke = self.convoke_available();
        let tap_payment = self.activation_tap_payment;
        let tap_mana_bounds = |recipe: ManaProduction| {
            let (mask, amount) = match recipe {
                ManaProduction::Fixed(mana) => {
                    return Some((mana.map(u128::from), mana.into_iter().map(u128::from).sum()));
                }
                ManaProduction::Choice { mask, amount }
                | ManaProduction::Combination { mask, amount } => (mask, amount),
                _ => return None,
            };
            let amount = u128::from(amount);
            Some((
                std::array::from_fn(|color| if mask & (1 << color) != 0 { amount } else { 0 }),
                if mask & 63 != 0 { amount } else { 0 },
            ))
        };
        let needs_web_return = self
            .cast_costs
            .as_deref()
            .is_some_and(CostContext::needs_web_return);
        let check_sources = self.needs_stationary_source_check();
        if self.has_graveyard_borrower()
            || self.dynamic_tap_context(goal)
            || (check_sources && !self.stationary_mana_sources(goal))
        {
            return false;
        }
        let mut upper = mana_lots::available(self.mana, &self.lots, purpose);
        let mut quantity = upper.into_iter().fold(0u128, u128::saturating_add);
        // Plain creatures need not be mana resources. Count every exact owned
        // untapped body, including sick creatures and the source itself: other
        // filters and reservations can only shrink this generous witness pool.
        let count_untapped_creatures = || {
            self.game
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, _)| {
                    let id = *id as CardId;
                    let object = self.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller == goal.actor
                        && !object.tapped
                        && ability_world::CharacteristicWorld::kinds(self, id) & 1 != 0
                })
                .count()
        };
        let mut creature_tap_upper = None;
        let mut group_minimum = usize::MAX;
        let mut group_colors = [0u128; 6];
        let mut group_quantity = 0u128;
        let mut tap_contributors = 0u64;
        let mut tap_contributors_without_mana = 0u64;
        let mut filters = false;
        let mut conversion_limit = 0u128;
        // Treasure-only spells can exclude even untagged floating mana.
        // A filter may spend that mana, so compare the actual pools.
        let mut excluded_mana = upper != self.mana;
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let mut committed_inputs = 0u128;
        for (id, _) in self.game.state.objects.iter().enumerate() {
            let id = id as CardId;
            let object = self.object(id);
            if object.zone == Zone::Command {
                return false;
            }
            if object.zone != Zone::Battlefield {
                continue;
            }
            let web_creature = needs_web_return
                && object.controller == goal.actor
                && ability_world::CharacteristicWorld::kinds(self, id) & 1 != 0;
            if web_creature && object.tapped {
                return false;
            }
            if !self.fixed_tap_characteristics_with_sources(id, check_sources) {
                return false;
            }
            // Control is fixed here and borrowing has been ruled out. Opposing
            // static effects still matter above. Count mana abilities granted
            // by those effects on the payer's own permanents below.
            if object.controller != goal.actor {
                continue;
            }
            let mut tap_colors = [0u128; 6];
            let mut tap_quantity = 0;
            let mut can_filter = false;
            if !object.tapped {
                if let Some(color) = query.intrinsic_mana(id) {
                    tap_colors[color] = 1;
                    tap_quantity = 1;
                }
                for grant in query.mana_grants(id) {
                    if grant.sacrifice || web_creature {
                        return false;
                    }
                    // Count even restricted grants. The exact search applies
                    // the recipient's tag and whether it can pay this goal.
                    let Some((colors, quantity)) = tap_mana_bounds(grant.production.base()) else {
                        return false;
                    };
                    for (bound, produced) in tap_colors.iter_mut().zip(colors) {
                        *bound = (*bound).max(produced);
                    }
                    tap_quantity = tap_quantity.max(quantity);
                }
            }
            if web_creature && tap_quantity > 0 {
                return false;
            }
            for (index, ability) in object.card.activations().iter().enumerate() {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                let cost = ability.cost;
                let group_taps = cost.additional.and_then(|spec| {
                    let EffectChoiceKind::TapPermanents(amount) = spec.kind.payment_kind() else {
                        return None;
                    };
                    (amount != 0 && spec.filter.kinds == 1).then_some(amount as usize)
                });
                if !matches!(ability.program, [Instruction::AddMana(_)])
                    || object.card.activation_put_counter(index as u16).is_some()
                    || ability.source_zone() != Zone::Battlefield
                    || (!cost.tap && group_taps.is_none() && !Self::losing_filter(ability))
                    || cost.sacrifice
                    || cost.exile_self
                    || cost.discard
                    // Ignore ordinary life costs for an upper bound. They can
                    // only remove tap options; replacement payments may move
                    // cards and therefore retain the complete search.
                    || (cost.life != 0 && self.life_replacement_possible)
                    || cost.remove.is_some()
                    || cost.loyalty.is_some()
                    || cost.additional.is_some_and(|spec| {
                        !matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                    })
                {
                    return false;
                }
                if cost.mana_options().any(|mana| {
                    mana.generic != 0 || mana.colored.into_iter().any(|amount| amount != 0)
                }) {
                    if !self.unit_filter(id, index as u16) {
                        return false;
                    }
                    filters = true;
                    if !cost.tap {
                        // This source can filter repeatedly even while tapped.
                        // A locked output supplies a color, never extra quantity.
                        conversion_limit = u128::MAX;
                        for &(source, slot, output) in committed {
                            if source == self.reference(id) && usize::from(slot) == index {
                                committed_inputs += 1;
                                for (bound, amount) in upper.iter_mut().zip(output) {
                                    *bound = bound.saturating_add(u128::from(amount));
                                }
                            }
                        }
                    } else if !object.tapped {
                        // Count the gross output, but credit a specific color
                        // only when charging for that selected activation.
                        can_filter = true;
                        tap_quantity = tap_quantity.max(1);
                        if let Some(&(_, slot, output)) = committed
                            .iter()
                            .find(|(source, ..)| *source == self.reference(id))
                            && usize::from(slot) == index
                        {
                            committed_inputs += 1;
                            for (bound, amount) in tap_colors.iter_mut().zip(output) {
                                *bound = (*bound).max(u128::from(amount));
                            }
                        }
                    }
                    continue;
                }
                // Neither a tap nor a reveal changes the colors or
                // membership of controlled permanents in this fixed world.
                let recipe = production.base();
                let fixed = match recipe {
                    ManaProduction::ColorsAmongControlledPermanents
                    | ManaProduction::ChosenColor
                    | ManaProduction::ChosenColorAmount(_)
                    | ManaProduction::CommanderIdentity
                    | ManaProduction::TapLegendaryPermanentColor => recipe.in_world(self, id),
                    ManaProduction::TapChoiceAtCreaturePowerThreshold { .. }
                    | ManaProduction::TapManaAtCreaturePowerThreshold { .. } => {
                        self.production_upper(recipe)
                    }
                    _ => recipe,
                };
                // Compute maxima directly; do not enumerate a combinatorial
                // production domain just to obtain a conservative upper bound.
                let Some((colors, amount)) = tap_mana_bounds(fixed) else {
                    return false;
                };
                // The route audit above uses all printed templates. In
                // this fixed world a removed printed ability cannot return.
                if (cost.tap && object.tapped)
                    || !ability_world::CharacteristicWorld::printed_abilities_available(self, id)
                {
                    continue;
                }
                if needs_web_return && (web_creature || cost.additional.is_some()) {
                    // Even mana ineligible for this spell can tap a creature.
                    return false;
                }
                if let ManaProduction::Tagged { quality, .. } = production
                    && !mana_lots::Quality::capture(self, id, *quality).eligible(purpose)
                {
                    excluded_mana = true;
                    continue;
                }
                if let Some(group_taps) = group_taps {
                    if *creature_tap_upper.get_or_insert_with(count_untapped_creatures) < group_taps
                    {
                        continue;
                    }
                    if !cost.tap {
                        // Copies and different abilities draw from one tap pool.
                        group_minimum = group_minimum.min(group_taps);
                        group_quantity = group_quantity.max(amount);
                        for (bound, amount) in group_colors.iter_mut().zip(colors) {
                            *bound = (*bound).max(amount);
                        }
                        continue;
                    }
                }
                // Every admitted mana cost taps without a departure or
                // conversion. It can neither re-enter nor untap a source.
                for (bound, amount) in tap_colors.iter_mut().zip(colors) {
                    *bound = (*bound).max(amount);
                }
                tap_quantity = tap_quantity.max(amount);
            }
            if tap_payment
                .is_some_and(|payment| payment.eligible(self, goal.actor, self.reference(id)))
            {
                tap_contributors += 1;
                tap_contributors_without_mana += u64::from(tap_quantity == 0);
            }
            for (bound, amount) in upper.iter_mut().zip(tap_colors) {
                *bound = bound.saturating_add(amount);
            }
            // Several filtering abilities on one permanent still share its tap.
            conversion_limit = conversion_limit.saturating_add(u128::from(can_filter));
            quantity = quantity.saturating_add(tap_quantity);
        }
        if filters || !committed.is_empty() {
            // An otherwise unusable lot may still pay for a conversion. Keep
            // those worlds, changing sources and contributions on exact search.
            if !filters
                || excluded_mana
                || !matches!(purpose, mana_lots::Purpose::Spell(spell) if !spell.opposing_ice_exile)
                || self.cast_costs.is_some()
                || self.has_contributions()
                || (!check_sources && !self.fixed_payment_inventory(Self::tap_or_filter))
            {
                return false;
            }
            return (linked_planner().tap_deficit)(&planner::TapBounds::Filters {
                quantity,
                free: upper,
                required: cast_origins::payment_goal(self, goal, purpose).required,
                spell_total: goal.mana_total(),
                conversion_limit,
                committed_inputs,
            });
        }
        // These fixed routes can tap only noncreatures, and the pending
        // return cannot itself make its missing creature tapped.
        if needs_web_return {
            return true;
        }
        let creatures = if convoke || group_minimum != usize::MAX {
            *creature_tap_upper.get_or_insert_with(count_untapped_creatures)
        } else {
            0
        };
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        let tap_cap = tap_payment.map_or(0, |payment| {
            let used = self
                .cast_costs
                .as_ref()
                .map_or(0, |context| context.tap_payment_used);
            payment.cap().saturating_sub(used as u64)
        });
        (linked_planner().tap_deficit)(&planner::TapBounds::Ordinary {
            quantity,
            colors: upper,
            required: adjusted.required,
            generic: adjusted.generic,
            ignore_colors: purpose.opposing_ice_exile(),
            creatures,
            convoke,
            group_minimum,
            group_quantity,
            group_colors,
            tap_cap,
            contributors: tap_contributors,
            nonproducers: tap_contributors_without_mana,
        })
    }
    /// A flexible producer can contribute to several individual color bounds,
    /// but it cannot produce its full amount for all those colors at once.
    /// Bound every subset of requested colors in a finite printed-mana world.
    fn joint_colors_possible(&self, goal: &FundingGoal) -> bool {
        let required_mask = goal
            .required
            .iter()
            .enumerate()
            .fold(0u8, |mask, (color, &amount)| {
                mask | (u8::from(amount != 0) << color)
            });
        if required_mask.count_ones() < 2 {
            return true;
        }
        let state = &self.game.state;
        if self.has_contributions()
            || self.cast_costs.is_some()
            || self.required_face_up.is_some()
            || self.entry_projection.is_some()
            || self.continuation.is_some()
            || self.controls().is_some()
            || state.temporary_controls.is_some()
            || self.temporary_copy_rows_state().is_some()
            || self.copy_recipes.is_some()
            || state.borrowed_links.is_some()
            || state.borrowed_slots.is_some()
            || state.graveyard_borrowing.is_some()
            || state.self_granted_abilities.is_some()
            || !state.tap_sources.is_empty()
            || self.tap_mana_effects_upper(false) != ([0; 6], 1)
            || matches!(self.purpose, mana_lots::Purpose::Spell(spell)
                if spell.spend_any_mana || spell.spend_any_color || spell.opposing_ice_exile || spell.color_payment_source.is_some() || spell.linked_mana_source.is_some())
            || self.roles().is_some_and(|roles| {
                !roles.source_linked_effects.is_empty() || !roles.basic_land_types.is_empty()
            })
            || self
                .static_sources()
                .iter()
                .chain(self.attachment_sources())
                .any(|&id| {
                    let card = self.object(id).card;
                    (matches!(self.purpose, mana_lots::Purpose::Spell(_))
                        && card.has_cast_origin_abilities())
                        || card
                            .static_ability_groups()
                            .iter()
                            .flat_map(|g| g.fragments)
                            .any(|fragment| {
                                matches!(
                                    fragment,
                                    StaticAbilityFragment::ChosenBasicLandType
                                        | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                                        | StaticAbilityFragment::ControlledLandsAllBasicTypes
                                        | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                                        | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                                        | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                                        | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                                        | StaticAbilityFragment::AttachmentMana(_)
                                        | StaticAbilityFragment::AttachmentManaActivation(_)
                                        | StaticAbilityFragment::AttachmentCreatureMana(_)
                                        | StaticAbilityFragment::AttachmentLandMana(_)
                                        | StaticAbilityFragment::AttachmentSacrificeMana(_)
                                        | StaticAbilityFragment::LandMana { .. }
                                        | StaticAbilityFragment::ControlledPermanentTapMana { .. }
                                        | StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                                        | StaticAbilityFragment::SourceConditionalTapMana { .. }
                                        | StaticAbilityFragment::ControlledTokenTapMana { .. }
                                        | StaticAbilityFragment::ControlledSubtypeTapMana { .. }
                                        | StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. } | StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. }
                                        | StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_)
                                        | StaticAbilityFragment::OtherControlledPermanentTapMana(_)
                                        | StaticAbilityFragment::SpendAnyColorForCreatureActivations
                                        | StaticAbilityFragment::SpendManaAsAnyColor
                                ) || fragment.controlled_subtype_mana_template(card, true).is_some()
                            })
                })
            || state.exile_links.iter().any(|link| {
                let card = self.object(link.exiled.card).card;
                // An immediate linked return can put a new producer, copy, or
                // mana provider onto the battlefield during the search.
                !next_entry_copies::rows(self).is_empty()
                    || card.is_land()
                    || card.mana_color().is_some()
                    || card.entry_copy().is_some()
                    || !card.static_ability_groups().is_empty()
                    || card
                        .activations()
                        .iter()
                        .any(|a| a.mana_production().is_some())
            })
        {
            return true;
        }

        let mut fixed = self.mana;
        let mut flexible = [0u128; 64];
        for resource in &self.resources {
            let object = &resource.object;
            if object.zone != Zone::Battlefield || object.controller != self.actor {
                continue;
            }
            if !object.tapped {
                for color in object
                    .card
                    .printed_intrinsic_mana_colors()
                    .chain(object.card.mana_color())
                {
                    fixed[color] = fixed[color].saturating_add(1);
                }
            }
            for ability in object.card.activations() {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                let cost = ability.cost;
                if ability.source_zone() != Zone::Battlefield {
                    return true;
                }
                if cost.tap && object.tapped {
                    continue;
                }
                if !(cost.tap || cost.sacrifice || cost.exile_self) {
                    return true;
                }
                // Count every printed option separately and ignore costs, guards,
                // and mana restrictions. Each of these only increases the bound.
                match production.base() {
                    ManaProduction::Fixed(mana) => {
                        for (total, amount) in fixed.iter_mut().zip(mana) {
                            *total = total.saturating_add(u128::from(amount));
                        }
                    }
                    ManaProduction::Choice { mask, amount }
                    | ManaProduction::Combination { mask, amount } => {
                        let total = &mut flexible[usize::from(mask & required_mask)];
                        *total = total.saturating_add(u128::from(amount));
                    }
                    _ => return true,
                }
            }
        }
        (linked_planner().joint_colors_possible)(goal.required, required_mask, fixed, &flexible)
    }

    fn mismatched_bound_source(&self) -> bool {
        self.game
            .state
            .bound_sources
            .iter()
            .flat_map(|ids| ids.iter())
            .any(|&id| {
                let object = self.object(id);
                object.zone == Zone::Battlefield
                    && object
                        .card
                        .bound_face()
                        .is_some_and(|bound| Some(bound) != self.day_night)
            })
    }

    fn optimistic(&self, goal: &FundingGoal) -> bool {
        self.optimistic_with_tap_input(goal, None)
    }

    fn mana_inventory_can_change(&self, goal: &FundingGoal) -> bool {
        // A payment can change which activated abilities a creature inherits,
        // so a bound built from the current inventory can miss a continuation.
        if self.inheritance_possible {
            return true;
        }
        // Paying a mana cost can restore a suppressed bound ability and expose
        // an opposite face whose mana production is absent from this bound.
        if self.mismatched_bound_source() {
            return true;
        }
        // Removing Time counters can enable guarded mana abilities that are
        // absent from the current readiness bounds. Use exact search in that case.
        if self.named_counters.as_ref().is_some_and(|rows| {
            rows.iter().any(|row| {
                let object = row.object();
                self.object(object.card).zone == Zone::Battlefield
                    && self.object(object.card).controller == goal.actor
                    && self.reference(object.card) == object
                    && row.count(CounterKind::Time) != 0
                    && self
                        .mana_activations(object.card)
                        .any(|(_, ability, _, _, _)| ability.mana_removes_time_counter())
            })
        }) {
            return true;
        }
        // A mana activation can change counters and expose a guarded producer
        // or change its output. The current inventory cannot exclude those continuations.
        if self.resources.iter().any(|resource| {
            let object = &resource.object;
            object.controller == goal.actor
                && object.zone == Zone::Battlefield
                && self
                    .mana_activations(resource.id)
                    .any(|(_, ability, _, _, _)| {
                        (!object.tapped || !ability.cost.tap)
                            && (ability.all_source_counter_cost().is_some()
                                || matches!(
                                    ability.mana_followup(),
                                    Some(
                                        ManaFollowup::Place { amount: 1.., .. }
                                            | ManaFollowup::DamageController(_)
                                            | ManaFollowup::GainLife(_)
                                            | ManaFollowup::GainLifeIfControlsAny { .. }
                                    )
                                ))
                    })
        }) {
            return true;
        }
        // A later mana sacrifice may both add graveyard payment resources and
        // change whether delve is granted. Battlefield mana alone is no bound.
        if matches!(self.purpose, mana_lots::Purpose::Spell(_)) && delve::potential(self) {
            return true;
        }
        if self.resources.iter().any(|r| {
            r.object.zone != Zone::Battlefield && self.mana_activations(r.id).next().is_some()
        }) {
            // The legacy battlefield-only bound cannot rule out source-zone
            // mana. Exact moves/visited states still determine reachability.
            return true;
        }
        false
    }

    fn optimistic_with_tap_input(
        &self,
        goal: &FundingGoal,
        tap: Option<(&FundingGoal, Mana)>,
    ) -> bool {
        if self.mana_inventory_can_change(goal) {
            return true;
        }
        let input = if let Some((child, output)) = tap {
            // A zero vector can leave color selection until after payment.
            // Never treat that as a commitment to produce no colored mana.
            if output != [0; 6]
                && let Some((source, index, ..)) = &child.source
                && self.fixed_taps_cannot_pay(goal, &[(*source, *index, output)])
            {
                return false;
            }
            child.mana_total()
        } else {
            if self.fixed_mana_cannot_pay(goal) {
                return false;
            }
            0
        };
        // A departure may reveal off-battlefield abilities on either front or
        // meet a zone-count guard. The current inventory cannot bound them.
        if self.active_melds().next().is_some() || self.active_merges().next().is_some() {
            return true;
        }
        // A sacrifice may supply a new borrowed mana ability. Library cards
        // retained for a life replacement cannot borrow there. In that case
        // use only the paired-tap proof, never the general quantity or color
        // estimates.
        let borrower = self.has_graveyard_borrower();
        if borrower
            && self.resources.iter().any(|r| {
                r.object.zone != Zone::Library
                    && r.object.card.graveyard_activation_scope().is_some()
            })
        {
            return true;
        }
        // A funding departure may end a source-bound or attached control
        // effect and make previously opposing mana sources available. The
        // current-controller inventory cannot bound that future world.
        // ControlBase and source-independent ControlEffect rows are stable
        // for their object's incarnation throughout a mana payment. They do
        // not by themselves cause an opposing source to change controllers.
        if self.roles().is_some_and(|roles| {
            roles
                .source_linked_effects
                .iter()
                .any(|row| row.kind.changes_control())
        }) || self
            .attachment_sources()
            .iter()
            .any(|&id| self.object(id).card.controls_attached())
        {
            return true;
        }
        // A source-bound copy can restore a producer or discount. Check
        // projected rows, including hidden source-bound copy layers.
        if self
            .temporary_copy_rows_state()
            .as_ref()
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    self.object(row.object.card).zone == Zone::Battlefield
                        && self.reference(row.object.card) == row.object
                        && row
                            .layers
                            .iter()
                            .any(|layer| layer.value.deadline.source().is_some())
                })
            })
        {
            return true;
        }
        // A tap-only quantity bound counts chosen basic land types, even
        // though they remove printed abilities. Try it before the general
        // fallback for removals that a sacrifice could undo.
        let linked = !self.game.state.exile_links.is_empty();
        if linked && !borrower && tap.is_none() && self.linked_activation_shortfall() {
            return false;
        }
        if ability_world::CharacteristicWorld::has_ability_removal(self) {
            return true;
        }
        if !borrower && input == 0 && !self.joint_colors_possible(goal) {
            return false;
        }
        if linked || borrowed_activations::has_shared_links(self.game) {
            return true;
        }
        // The bound already includes the full output of each possible tap.
        // A committed input consumes mana in addition to the parent payment.
        // Compare quantities only: activation-only mana may fund that input.
        let needed = goal.mana_total() + input;
        let effects = self.tap_mana_effects_upper(false);
        let (upper, fixed_pairs) = self.mana_upper_until(needed, effects, input != 0);
        if borrower {
            return !fixed_pairs || upper >= needed;
        }
        if upper < needed {
            return false;
        }
        let covers_cost = |upper| payable(upper, goal.required, u64::from(goal.generic));
        if input != 0 || covers_cost(self.mana) {
            return true;
        }
        // Substitution may be lost or restored by virtual sacrifices. Keep the
        // color bound conservative; the exact leaf uses the overlay.
        if let mana_lots::Purpose::Spell(spell) = self.purpose
            && (spell.spend_any_mana
                || spell.spend_any_color
                || spell.color_payment_source.is_some()
                || spell.linked_mana_source.is_some()
                || self.static_sources().iter().any(|&id| {
                    self.game.state.objects[id as usize]
                        .card
                        .has_cast_origin_abilities()
                }))
        {
            return true;
        }
        if goal.required[..5] != [0; 5]
            && (cast_origins::spends_mana_as_any_color(self, goal.actor)
                || (matches!(self.purpose, mana_lots::Purpose::Activation(_))
                    && self
                        .static_sources()
                        .iter()
                        .any(|&id| self.object(id).card.has_activation_mana_flexibility())))
        {
            return true;
        }
        // Paying a mana ability's costs can restore a suppressed ability or
        // enable a conditional grant. Include its possible colors in the bound.
        if matches!(self.purpose, mana_lots::Purpose::Spell(spell) if improvise::potential(self, spell.card))
            || self.game.state.borrowed_links.is_some()
            || ability_world::CharacteristicWorld::has_ability_removal(self)
            || self.static_sources().iter().any(|&id| {
                let source = self.object(id);
                source.zone == Zone::Battlefield
                    && source.controller == goal.actor
                    && source.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                                    | StaticAbilityFragment::SourceConditionalTapMana { .. }
                            )
                        })
                    })
            })
        {
            let upper = self.possible_color_upper();
            return upper
                .into_iter()
                .zip(goal.required)
                .all(|(available, required)| available >= u128::from(required));
        }
        let mut upper = self.mana;
        let (tap_bonus, tap_factor) = effects;
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        for resource in &self.resources {
            let object = &resource.object;
            if object.zone != Zone::Battlefield || object.controller != goal.actor {
                continue;
            }
            let tap_ready = !object.tapped
                && (self.kinds(resource) & 1 == 0
                    || !object.summoning_sick
                    || ability_world::CharacteristicWorld::activation_keywords(self, resource.id)
                        .contains(Keywords::HASTE));
            if tap_ready {
                // Overestimate: a later payment may change this source's subtype.
                for (total, amount) in upper.iter_mut().zip(tap_bonus) {
                    *total = total.saturating_add(amount);
                }
                for grant in query.mana_grants(resource.id) {
                    self.production_upper(grant.production).visit(|mana| {
                        for i in 0..6 {
                            upper[i] = upper[i]
                                .saturating_add(u128::from(mana[i]).saturating_mul(tap_factor));
                        }
                        false
                    });
                }
            }
            if tap_ready && let Some(color) = query.intrinsic_mana(resource.id) {
                upper[color] = upper[color].saturating_add(tap_factor);
                // This bound can only grow. Once the pool and intrinsic taps
                // suffice, further producers and contributions cannot make
                // the bound reject. Exact search still checks the payment.
                if covers_cost(upper) {
                    return true;
                }
            }
            for (index, ability, borrowed, self_grant, template) in
                self.mana_activations(resource.id)
            {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                let mut readiness = *ability;
                if readiness.exhaust && exhaust::reuse_available(self, goal.actor) {
                    readiness.exhaust = false;
                }
                if goal
                    .source
                    .as_ref()
                    .is_some_and(|(source, pending, _, definition, slot, ..)| {
                        *definition
                            == template.map_or_else(
                                || {
                                    self_grant.map_or_else(
                                        || borrowed.map_or(object.card, |a| a.definition),
                                        |grant| grant.0,
                                    )
                                },
                                |grant| grant.granting_card,
                            )
                            && *slot == borrowed.map(|a| a.slot)
                            && source.card == resource.id
                            && object.generation == source.generation
                            && *pending == index
                    })
                    || !self.guard_available(ability.guard, resource.id, goal.actor)
                    || !Game::object_activation_available_with_kinds(
                        self,
                        resource.id,
                        object,
                        ability_world::CharacteristicWorld::counter_amounts(self, resource.id),
                        self.kinds(resource),
                        self.life,
                        &readiness,
                        if borrowed.is_some() {
                            0
                        } else {
                            index as usize
                        },
                        goal.actor,
                        false,
                    )
                {
                    continue;
                }
                let cost = ability.cost;
                let mut uses = if cost.tap || ability.has_use_limit() {
                    1
                } else {
                    u64::MAX
                };
                if cost.life > 0 && !self.life_replacement_possible {
                    uses = uses.min(
                        u64::try_from(self.life.max(0) / i128::from(cost.life)).unwrap_or(u64::MAX),
                    );
                }
                if let Some((kind, amount)) = cost.remove {
                    let count =
                        ability_world::CharacteristicWorld::counter_amounts(self, resource.id)
                            .available(kind);
                    uses = uses.min(u64::try_from(count / u128::from(amount)).unwrap_or(u64::MAX));
                }
                let mut maximum = [0u32; 6];
                self.production_upper(production).visit(|mana| {
                    for index in 0..6 {
                        maximum[index] = maximum[index].max(mana[index]);
                    }
                    false
                });
                let uses = u128::from(uses);
                let uses = if cost.tap {
                    uses.saturating_mul(tap_factor)
                } else {
                    uses
                };
                for index in 0..6 {
                    upper[index] = upper[index]
                        .saturating_add(uses.saturating_mul(u128::from(maximum[index])));
                }
            }
        }
        if self.purpose.opposing_ice_exile() {
            let contributions = self
                .convoke_masks()
                .into_iter()
                .map(u128::from)
                .sum::<u128>();
            return upper[5] >= u128::from(goal.required[5])
                && upper.into_iter().fold(contributions, u128::saturating_add)
                    >= goal.required.into_iter().map(u128::from).sum::<u128>()
                        + u128::from(goal.generic);
        }
        if self.has_contributions() {
            return convoke::payable(upper, goal.required, goal.generic, &self.convoke_masks());
        }
        covers_cost(upper)
    }
    fn convoke_masks(&self) -> [u64; 32] {
        let used = self
            .cast_costs
            .as_ref()
            .map_or(0, |context| context.tap_payment_used);
        self.contribution_masks(used)
    }
    fn contribution_masks(&self, tap_payment_used: usize) -> [u64; 32] {
        let ordinary = (self.convoke_available(), self.improvise_available());
        let mut masks = improvise::masks(self, self.actor, ordinary.0, ordinary.1, &[]);
        if let Some(payment) = self.activation_tap_payment {
            payment.add_exclusive_masks(
                self,
                self.actor,
                &mut masks,
                ordinary,
                &[],
                tap_payment_used,
            );
        }
        if self.delve_available() {
            masks[0] += delve::count(self, self.actor, self.payment_source, &[]);
        }
        masks
    }
    fn evidence_value(&self) -> u128 {
        // A mana payment may exile an existing graveyard card or create new
        // evidence by sacrificing a permanent. Read each exact virtual object
        // once rather than retaining the actual world's departed graveyard cards.
        self.game
            .state
            .objects
            .iter()
            .enumerate()
            .map(|(id, _)| self.object(id as CardId))
            .filter(|o| o.owner == self.actor && o.zone == Zone::Graveyard && o.is_card())
            .map(|o| u128::from(o.card.fixed_mana_value()))
            .sum()
    }
    fn visit_available_payments(
        &self,
        goal: &FundingGoal,
        emit: impl FnMut([u64; 6]) -> bool,
    ) -> bool {
        let purpose = self.live_mana_purpose();
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        let pool = mana_lots::available(self.mana, &self.lots, purpose);
        let supply = payment_symbols::Supply::eligible(pool, &self.lots, purpose);
        let mut emit = emit;
        visit_funding_payments(pool, adjusted.required, adjusted.generic, |payment| {
            supply.as_ref().is_none_or(|held| {
                held.accepts(
                    payment_symbols::Cost::adjusted(
                        goal.required,
                        adjusted,
                        goal.snow_cost(),
                        false,
                    ),
                    payment,
                )
            }) && emit(payment)
        })
    }

    pub(super) fn live_mana_purpose(&self) -> mana_lots::Purpose {
        self.purpose.with_live_characteristics(self, self.actor)
    }
    /// Final-purpose facts follow the speculative world, including subtype grants
    /// lost or gained while mana abilities are activated.
    fn payment_purpose(&self, goal: &FundingGoal) -> mana_lots::Purpose {
        if self.lots.is_empty() || !matches!(self.purpose, mana_lots::Purpose::Activation(_)) {
            return self.live_mana_purpose();
        }
        if let Some((object, ability, _, definition, slot, ..)) = goal.source.as_ref() {
            if let Some(departure) = self
                .payment_departures
                .iter()
                .find(|departure| departure.object == *object)
            {
                return mana_lots::Purpose::Activation(
                    departure
                        .source
                        .with_activation(definition.activation(*ability))
                        .with_activation_slot(*slot),
                );
            }
            if self.reference(object.card) == *object
                && self.object(object.card).zone == definition.activation(*ability).source_zone()
            {
                return mana_lots::Purpose::Activation(
                    mana_lots::Source::in_world(self, object.card)
                        .with_activation(definition.activation(*ability))
                        .with_activation_slot(*slot),
                );
            }
        }
        self.purpose
    }
    fn reachable(&self, goal: &FundingGoal, visited: &mut HashSet<FundingKey>) -> bool {
        self.reachable_with_evidence(goal, None, visited)
    }
    fn reachable_with_evidence(
        &self,
        goal: &FundingGoal,
        evidence: Option<u64>,
        visited: &mut HashSet<FundingKey>,
    ) -> bool {
        if let Some(query) = self.scoped_continuation_query() {
            return query.reachable_with_evidence(goal, evidence, visited);
        }
        self.reachable_with_completion(goal, evidence, visited, &mut |world| {
            world.complete_funding_continuation(goal)
        })
    }
    fn reachable_with_completion(
        &self,
        goal: &FundingGoal,
        evidence: Option<u64>,
        visited: &mut HashSet<FundingKey>,
        completion: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        (linked_planner().reachable)(planner::Search {
            world: self,
            goal,
            evidence,
            visited,
            completion,
        })
    }
    fn restore_payment_context(&mut self, parent: &Self) {
        self.purpose = parent.purpose;
        self.spell_lot_demand = parent.spell_lot_demand;
        self.payment_source = parent.payment_source;
        self.payment_mana_life_increase = parent.payment_mana_life_increase;
        self.exhaust_source_reuse_authorized = parent.exhaust_source_reuse_authorized;
        self.source_use_independent = parent.source_use_independent;
        self.required_face_up = parent.required_face_up;
        self.contributors = parent.contributors.clone();
        self.convoke = parent.convoke;
        self.activation_tap_payment = parent.activation_tap_payment;
        self.cost_group = parent.cost_group.clone();
        self.cast_costs = parent.cast_costs.clone();
        self.continuation = parent.continuation.clone();
        self.continuation_memo = parent.continuation_memo.clone();
        self.active_mana_keys = parent.active_mana_keys.clone();
        self.watched_sources = parent.watched_sources.clone();
    }
    // For an unresolved color, grant the symbol in every color. The net
    // loss of at least one mana is already unavoidable for a locked {2}.
    fn filter_input_deficit(
        &self,
        spell: &FundingGoal,
        source: ObjectRef,
        index: u16,
        output: Mana,
    ) -> bool {
        let credit = if output == [0; 6] { [1; 6] } else { output };
        !self.mana_inventory_can_change(spell)
            && self.fixed_taps_cannot_pay(spell, &[(source, index, credit)])
    }

    // In a fixed window the spell and its proposed mana ability must
    // both be paid from one inventory. Keep exact search for ordered
    // costs, nonmana contributions and changing sources.
    fn tap_input_deficit(&self, spell: &FundingGoal, child: &FundingGoal, output: Mana) -> bool {
        if let Some((source, index, _, card, None, ActivationCostRoute::Printed)) = &child.source
            && spell.actor == child.actor
            && child.mana_total() >= 2
            && self.reference(source.card) == *source
            && self.object(source.card).card == *card
            && Self::losing_filter(card.activation(*index))
        {
            return self.filter_input_deficit(spell, *source, *index, output);
        }
        matches!(self.purpose, mana_lots::Purpose::Spell(_))
            && spell.actor == child.actor
            && self.cast_costs.is_none()
            && !self.has_contributions()
            && child.requires_mana()
            && child
                .source
                .as_ref()
                .is_some_and(|(source, index, _, definition, slot, route)| {
                    slot.is_none()
                        && *route == ActivationCostRoute::Printed
                        && self.object(source.card).card == *definition
                        && Self::only_tap_mana(definition.activation(*index))
                })
            && !self.optimistic_with_tap_input(spell, Some((child, output)))
            && self.fixed_payment_inventory(Self::only_tap_mana)
    }

    fn visit_deferred(
        &self,
        step: &FundingMove,
        parent: Option<&FundingGoal>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if auto_tap::limits::active() {
            // Opening another activation would require its own funding search.
            auto_tap::limits::hand_off();
        }
        let output = step.output.as_ref().expect("deferred output");
        let cost = output.deferred_cost.expect("deferred cost");
        let key = output.instance;
        let rules = key.definition.activation(key.ability);
        let external = if let Some(cost) = &step.external {
            let Some(spec) = rules
                .cost
                .additional
                .and_then(|printed| cost.payment_spec(printed))
            else {
                return false;
            };
            Some((spec, cost.selection.objects()))
        } else {
            None
        };
        let goal = FundingGoal {
            actor: output.controller,
            required: cost.colored,
            generic: cost.generic,
            reserve: external.and_then(|(spec, objects)| match objects {
                [object] => Some((*object, spec)),
                _ => None,
            }),
            source: Some((
                key.source,
                key.ability,
                step.counters.clone(),
                key.definition,
                key.borrowed_slot,
                ActivationCostRoute::Printed,
            )),
        };
        if parent.is_some_and(|spell| {
            self.tap_input_deficit(spell, &goal, step.production)
                || self.pending_filter_deficit(Some((&goal, step.production)))
        }) {
            return false;
        }
        let mut child = self.clone();
        if let Some(source) = self.payment_source {
            child.watched_sources.push(source);
        }
        let keys = child
            .active_mana_keys
            .get_or_insert_with(|| self.game.active_mana_activation_keys());
        if keys.contains(&key) {
            return false;
        }
        keys.push(key);
        child.purpose = mana_lots::Purpose::Activation(
            mana_lots::Source::in_world(self, key.source.card)
                .with_activation(rules)
                .with_activation_slot(key.borrowed_slot),
        );
        child.payment_source = Some(key.source);
        let began_as_artifact = self.is_exact_artifact_permanent(key.source);
        child.artifact_activated[output.controller.index()] |= began_as_artifact;
        child.payment_mana_life_increase = step.mana_activation_life_increase;
        child.exhaust_source_reuse_authorized = exhaust::reuse_available(self, output.controller);
        child.source_use_independent = key.self_grant.is_some();
        child.required_face_up = None;
        child.contributors = None;
        child.convoke = false;
        child.activation_tap_payment = None;
        child.cost_group = external
            .and_then(|(spec, objects)| (objects.len() > 1).then(|| (spec, objects.to_vec())));
        child.cast_costs = None;
        child.continuation = None;
        child.continuation_memo = None;
        let evidence = external.and_then(|(spec, _)| evidence::threshold(spec));
        child.reachable_with_completion(&goal, evidence, &mut HashSet::new(), &mut |world| {
            let purpose = world.payment_purpose(&goal);
            let adjusted = cast_origins::payment_goal(world, &goal, purpose);
            let pool = mana_lots::available(world.mana, &world.lots, purpose);
            let mut found = false;
            funding_payments(pool, adjusted.required, adjusted.generic, |payment| {
                if found {
                    return;
                }
                mana_lots::visit_cost_allocations(
                    world.game,
                    world.mana,
                    &world.lots,
                    purpose,
                    payment,
                    payment_symbols::restricted(&world.lots).then(|| {
                        payment_symbols::Cost::adjusted(
                            goal.required,
                            adjusted,
                            goal.snow_cost(),
                            false,
                        )
                    }),
                    |allocation| {
                        if found {
                            return;
                        }
                        let mut paid = step.clone();
                        paid.payment = payment;
                        paid.allocation = allocation;
                        paid.output.as_mut().unwrap().deferred_cost = None;
                        paid.frozen = Some(Box::new(FrozenFundingActivation {
                            definition: key.definition,
                            borrowed_slot: key.borrowed_slot,
                            began_as_artifact,
                        }));
                        found = world.visit_applied(&paid, &mut |completed| {
                            let mut next = completed.clone();
                            next.restore_payment_context(self);
                            emit(&next)
                        });
                    },
                );
            });
            found
        })
    }
    fn action(&self, step: &FundingMove) -> Action {
        let card = self.resources[step.resource].id;
        if let Some((_, grant_timestamp)) = step.self_grant {
            return Action::AnnounceSelfGrantedMana {
                source: self.reference(card),
                grant_timestamp,
                counter_payment: step.counters.clone(),
                production: step.production,
            };
        }
        if let Some(grantor) = step.template_grant() {
            return Action::AnnounceGrantedManaTemplate {
                source: self.reference(card),
                grantor,
                ability: step.ability.expect("grant template slot"),
                production: step.production,
            };
        }
        if let Some(grantor) = step.grantor {
            if step.ability.is_some() {
                return Action::AnnounceGrantedMana {
                    card,
                    grantor,
                    production: step.production,
                };
            }
            return Action::TapGrantedMana {
                card,
                grantor,
                production: step.production,
            };
        }
        if step.has_pending_cost() {
            if let Some(borrowed) = step.borrowed {
                return borrowed.mana_action(step.counters.clone(), None, step.production);
            }
            return Action::AnnounceMana {
                card,
                ability: step.ability.expect("external mana ability"),
                counter_payment: step.counters.clone(),
                production: step.production,
            };
        }
        if let Some(borrowed) = step.borrowed {
            return borrowed.mana_action(
                step.counters.clone(),
                Some(concrete_payment(step.payment)),
                step.production,
            );
        }
        match step.ability {
            Some(ability) => Action::ActivateMana {
                card,
                ability,
                payment: concrete_payment(step.payment),
                counter_payment: step.counters.clone(),
                production: step.production,
            },
            None => Action::TapMana { card },
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn preview_battle_entry(&self, movement: &entries::EntryMove) -> Option<ObjectView> {
        self.ghost_entry_preview(movement)
    }
    pub(super) fn entry_replacement_has_subtype(
        &self,
        movement: &entries::EntryMove,
        subtype: &str,
    ) -> bool {
        let goal = FundingGoal {
            actor: movement.controller,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        FundingState::from_game(self, &goal).entry_replacement_has_subtype(movement, subtype)
    }

    pub(super) fn entry_counter_bonus_by_mana_value(
        &self,
        movement: &entries::EntryMove,
        filter: ReplacementFilter,
        maximum: u64,
        at_most: u16,
        above: u16,
    ) -> Option<u64> {
        let goal = FundingGoal {
            actor: movement.controller,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        FundingState::from_game(self, &goal)
            .entry_counter_bonus_by_mana_value(movement, filter, maximum, at_most, above)
    }
    pub(super) fn preview_entry_riot(
        &self,
        movement: &entries::EntryMove,
    ) -> Option<riot::Preparation> {
        let goal = FundingGoal {
            actor: movement.controller,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        FundingState::from_game(self, &goal).preview_entry_riot(movement)
    }
    pub(super) fn ghost_entry_preview(&self, movement: &entries::EntryMove) -> Option<ObjectView> {
        let goal = FundingGoal {
            actor: movement.controller,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        FundingState::from_game(self, &goal).preview_entry_view(movement)
    }
    pub(super) fn can_fund_cost_group(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        spec: AdditionalCost,
        group: &[ObjectRef],
    ) -> bool {
        if let Some(result) = self.preview_optional_cast_costs(
            goal.clone(),
            purpose,
            ObjectRef {
                card: CardId::MAX,
                generation: 0,
            },
            Some(spec),
            None,
            group,
            false,
            &[],
            &[],
        ) {
            return result;
        }
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(purpose);
        state.cost_group = Some((spec, group.to_vec()));
        state.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn can_fund_sacrifice_group(
        &self,
        goal: FundingGoal,
        _spec: AdditionalCost,
        group: &[ObjectRef],
    ) -> bool {
        let mut state = FundingState::from_game(self, &goal);
        state.sacrifice_group = group.to_vec();
        state.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn can_fund(&self, goal: FundingGoal) -> bool {
        let purpose = self.funding_purpose(&goal);
        self.can_fund_for(goal, purpose)
    }
    pub(super) fn can_fund_face_up(&self, goal: FundingGoal, object: ObjectRef) -> bool {
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(mana_lots::Purpose::face_up(self, object));
        state.required_face_up = Some(object);
        state.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn contributor_selection_fundable(
        &self,
        selected: &[ObjectRef],
        complete: bool,
    ) -> bool {
        let a = self
            .state
            .announcing
            .as_ref()
            .expect("contributor announcement");
        let goal = self.funding_goal(a);
        let mut world = FundingState::from_game(self, &goal);
        let selection = world
            .contributors
            .as_mut()
            .expect("Crew or Saddle requirement");
        selection.selected = selected.to_vec();
        selection.complete = complete;
        world.set_purpose(self.purpose_for_item(&a.item));
        if goal.required == [0; 6]
            && goal.generic == 0
            && a.activation_generic_increase == 0
            && goal
                .source
                .as_ref()
                .is_some_and(|(_, ability, _, definition, ..)| {
                    !definition.activation(*ability).cost.mana_component
                })
        {
            return goal.activation_life_payable(&world)
                && world.obligations(&goal)
                && world.reserved_costs_payable(&goal)
                && world
                    .contributors
                    .as_ref()
                    .is_none_or(|c| c.payable(&world));
        }
        world.reachable(&goal, &mut HashSet::new())
    }

    fn self_granted_goal(&self, goal: &FundingGoal) -> bool {
        self.state.announcing.as_ref().is_some_and(|a| {
            a.item.self_granted_activation.is_some()
                && goal
                    .source
                    .as_ref()
                    .is_some_and(|(source, index, _, definition, ..)| {
                        a.item
                            .source
                            .is_some_and(|s| s.object == *source && s.card == *definition)
                            && a.item.kind == StackKind::ActivatedAbility { ability: *index }
                    })
        })
    }
    fn mana_activation_life_increase_for_goal(&self, goal: &FundingGoal) -> u64 {
        let Some((source, ability, _, definition, slot, _)) = goal.source.as_ref() else {
            return 0;
        };
        if definition.activation(*ability).mana_production().is_none() {
            return 0;
        }
        if let Some(a) = self.state.announcing.as_ref()
            && a.item.borrowed_slot == *slot
            && a.item.kind == (StackKind::ActivatedAbility { ability: *ability })
            && a.item
                .source
                .is_some_and(|s| s.object == *source && s.card == *definition)
        {
            return a.item.mana_activation_life_increase;
        }
        if self.object_ref(source.card) != *source {
            return 0;
        }
        ability_world::CharacteristicWorld::mana_activation_life_increase(self, source.card)
    }

    pub(super) fn can_fund_for(&self, goal: FundingGoal, purpose: mana_lots::Purpose) -> bool {
        if let mana_lots::Purpose::Spell(spell) = purpose
            && self
                .prohibited_cast_values(goal.actor)
                .contains(&spell.mana_value)
        {
            return false;
        }
        if self.contributor_requirement(&goal).is_some() {
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(purpose);
            if goal.required == [0; 6]
                && goal.generic == 0
                && goal
                    .source
                    .as_ref()
                    .is_some_and(|(source, ability, _, definition, ..)| {
                        !definition.activation(*ability).cost.mana_component
                            && self.named_activation_generic_increase(source.card) == 0
                    })
            {
                return goal.activation_life_payable(&world)
                    && world.obligations(&goal)
                    && world.reserved_costs_payable(&goal)
                    && world
                        .contributors
                        .as_ref()
                        .is_none_or(|c| c.payable(&world));
            }
            return world.reachable(&goal, &mut HashSet::new());
        }
        if self.state.announcing.as_ref().is_some_and(|a| {
            a.cast_costs.is_some()
                || a.additional_cost()
                    .is_some_and(|s| s.kind.variable_cost_minimum().is_some())
        }) {
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(purpose);
            return world.reachable(&goal, &mut HashSet::new());
        }
        if let Some(result) = self.preview_optional_cast_costs(
            goal.clone(),
            purpose,
            ObjectRef {
                card: CardId::MAX,
                generation: 0,
            },
            goal.reserve.map(|(_, spec)| spec),
            None,
            &goal.reserve.map(|(r, _)| r).into_iter().collect::<Vec<_>>(),
            goal.reserve.is_some(),
            &[],
            &[],
        ) {
            return result;
        }
        if let Some(a) = &self.state.announcing
            && !a.additional_paid
            && let Some(spec) = a.counter_cost_spec()
        {
            return self.counter_cost_fundable(
                goal,
                purpose,
                spec,
                a.creature_counter_cost
                    .as_ref()
                    .map_or(&[], |v| v.as_slice()),
            );
        }
        if let Some(a) = &self.state.announcing
            && !a.additional_paid
            && let Some(group) = &a.additional_group
        {
            let spec = a.additional_cost().expect("selected tap cost");
            if !group.iter().all(|&r| {
                self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .object,
                    r,
                )
            }) {
                return false;
            }
        }
        let object = goal
            .source
            .as_ref()
            .and_then(|(r, ..)| self.state.objects.get(r.card as usize));
        let reserve = goal
            .reserve
            .and_then(|(r, _)| self.state.objects.get(r.card as usize));
        if !reserve_obligations(self, &goal, reserve, |card| self.keywords(card))
            || !source_obligations(
                self,
                &goal,
                object,
                goal.source
                    .as_ref()
                    .map_or(CounterAmounts::default(), |(r, ..)| {
                        self.counter_amounts(r.card)
                    }),
                object.map_or(0, |o| {
                    self.object_kinds(goal.source.as_ref().unwrap().0.card, o)
                }),
                self.state.players[goal.actor.index()].life,
                self.mana_activation_life_increase_for_goal(&goal),
                self.exhaust_reuse_authorized_for_goal(&goal),
                self.self_granted_goal(&goal),
            )
        {
            return false;
        }
        let adjusted = cast_origins::payment_goal(self, &goal, purpose);
        let pool = self.available_mana(goal.actor, purpose);
        // The common prefunded path needs no resource graph or heap allocations.
        if mana_requirements_payable(
            self,
            goal.actor,
            purpose,
            pool.map(u128::from),
            self.mana_lots(goal.actor),
            adjusted,
            (goal.required, goal.snow_cost()),
        ) && snow_payable(
            pool.map(u128::from),
            adjusted.required,
            adjusted.generic,
            goal.snow_cost(),
            self.mana_lots(goal.actor),
            purpose,
        ) && goal.activation_life_payable(self)
            && activation_counter_placement_payable(self, &goal)
            && source_exile_payable(self, &goal)
            && goal.source_sacrifice_payable(self)
            && goal.reserved_sacrifice_payable(self)
            && goal.reserve.is_none_or(|(reference, spec)| {
                spec.kind.craft_materials().is_none()
                    || !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        reference.card,
                    )
            })
        {
            return true;
        }
        if !goal.requires_mana()
            && goal
                .source
                .as_ref()
                .is_some_and(|(_, index, _, definition, ..)| {
                    !definition.activation(*index).cost.mana_component
                })
            && (!goal.activation_life_payable(self)
                || !goal.source_sacrifice_payable(self)
                || !goal.reserved_sacrifice_payable(self))
        {
            return false;
        }
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(purpose);
        state.reachable(&goal, &mut HashSet::new())
    }
    // Numeric funding fixtures use the default-purpose convenience wrapper;
    // runtime spell callers always provide their actual face purpose.
    pub(super) fn can_fund_convoke_for(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
    ) -> bool {
        self.can_fund_contributions_for(goal, purpose, true)
    }
    pub(super) fn can_fund_contributions_for(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        convoke: bool,
    ) -> bool {
        let artifact = matches!(purpose, mana_lots::Purpose::Spell(spell) if improvise::available(self, goal.actor, spell.card));
        if convoke::payable_in(
            self,
            goal.actor,
            purpose,
            self.available_mana(goal.actor, purpose).map(u128::from),
            self.mana_lots(goal.actor),
            goal.required,
            goal.generic,
            &improvise::masks(
                self,
                goal.actor,
                match purpose {
                    mana_lots::Purpose::Spell(spell) => {
                        convoke::available(self, goal.actor, spell.card, spell.cast_from_exile)
                    }
                    _ => convoke,
                },
                artifact,
                &[],
            ),
        ) {
            return true;
        }
        let mut state = FundingState::from_game_with_convoke(self, &goal, convoke);
        state.set_purpose(purpose);
        state.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn can_fund_evidence_for(
        &self,
        goal: FundingGoal,
        source: ObjectRef,
        threshold: u64,
        purpose: mana_lots::Purpose,
    ) -> bool {
        let selection = self
            .state
            .announcing
            .as_ref()
            .filter(|a| {
                a.item.controller == goal.actor
                    && a.item
                        .source
                        .is_some_and(|identity| identity.object == source)
            })
            .and_then(|a| a.evidence.as_deref());
        self.preview_optional_cast_costs(
            goal,
            purpose,
            source,
            Some(evidence::cost(threshold)),
            None,
            selection.map_or(&[], |e| e.selected.as_slice()),
            selection.is_some_and(|e| e.complete),
            &[],
            &[CastCostClause::Additional],
        )
        .expect("an evidence clause always has an ordered payment preview")
    }
    pub(super) fn announcement_payment_request(
        &self,
        viewer: Player,
    ) -> Option<PaymentRequestView> {
        let viewer = self.choice_information_player(viewer);
        if self.semantic_actor() != Some(viewer)
            || matches!(
                self.state.pending,
                Pending::Saddle { .. } | Pending::Crew { .. }
            )
        {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
        // A hybrid equivalent may still be pending during mode selection too.
        // Project a fixed payment only after that cost has been committed.
        if viewer != a.item.controller
            || self.activation_mana_spent(a)
            || a.additional_paid
            || !a.pay_window
            || (a.has_x_cost() && a.item.x.is_none())
            || a.needs_offspring()
            || a.needs_teamwork()
            || a.needs_blight()
            || a.needs_kicker()
            || matches!(self.state.pending, Pending::Defiler { .. })
            || a.needs_waterbend_cost()
            || a.needs_gift()
            || a.needs_bargain()
            || a.needs_evidence()
            || a.additional_cost().is_some_and(forage::is_forage_cost) && a.forage.is_none()
            || a.needs_mana_cost()
            || a.activation_order_costs().is_some()
            || a.spell_order_costs.is_some()
            || (a
                .item
                .source
                .expect("cost announcement has object source")
                .card
                .tiered_costs()
                .is_some()
                && a.item.mode.is_none())
            || (a
                .additional_cost()
                .is_some_and(|spec| !forage::is_forage_cost(spec))
                && !a
                    .additional_cost()
                    .is_some_and(|s| evidence::threshold(s).is_some())
                // Untap choices only open *after* paying the activation.
                && !a.additional_cost().is_some_and(|s| matches!(s.kind, EffectChoiceKind::UntapCreatures(_)))
                && a.additional.is_none()
                && !a.additional_group_complete)
            || a.evidence.as_ref().is_some_and(|e| !e.complete)
            || a.forage.as_ref().is_some_and(|f| !f.complete())
        {
            return None;
        }
        let goal = self.funding_goal(a);
        let adjusted = cast_origins::payment_goal(self, &goal, self.purpose_for_item(&a.item));
        Some(PaymentRequestView {
            required: adjusted.required,
            generic: adjusted.generic.min(u64::from(u32::MAX)) as u32,
            additional_generic: adjusted.generic.saturating_sub(u64::from(u32::MAX)),
            counters: a.counter_payment.clone(),
            production: a.production,
        })
    }
    pub(super) fn harmonize_proposal_fundable(
        &self,
        a: &Announcement,
        object: Option<ObjectRef>,
        total: ManaCost,
    ) -> bool {
        let mut proposal = a.clone();
        proposal.harmonizer = Some(object);
        proposal.total_cost = Some(total);
        if delve::potential(self) {
            proposal.add_cast_cost_clause(CastCostClause::Mana);
        }
        if let Some(reference) = object {
            proposal.add_cast_cost_clause(CastCostClause::Harmonize(reference));
        }
        proposal.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        let goal = self.funding_goal(&proposal);
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &a.item),
        );
        world.set_purpose(self.purpose_for_item(&a.item));
        world.set_tap_payment(proposal.tap_payment());
        world.set_cost_context(Some(&proposal));
        world.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn blight_x_cost_fundable(&self, a: &Announcement, cost: ManaCost, x: u32) -> bool {
        let mut proposal = a.clone();
        proposal.item.x = Some(x);
        proposal.cost = Some(cost);
        proposal.total_cost = None;
        proposal.initialize_cast_costs(convoke::item_cost_potential(self, &proposal.item));
        let goal = self.funding_goal(&proposal);
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &proposal.item),
        );
        world.set_purpose(self.purpose_for_item(&proposal.item));
        world.set_cost_context(Some(&proposal));
        world.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn cost_discount_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        let mut intervals: Vec<XInterval> = Vec::new();
        for count in 0..=self.cost_discount_limit(
            a.printed_additional_cost().expect("discount cost").kind,
            a.item.controller,
            a.item.source.expect("spell source").id,
        ) {
            if !self.cost_discount_announcement_fundable(a, a.cost, count) {
                continue;
            }
            if let Some(last) = intervals.last_mut()
                && last.maximum.checked_add(1) == Some(count)
            {
                last.maximum = count;
            } else {
                intervals.push(XInterval {
                    minimum: count,
                    maximum: count,
                });
            }
        }
        intervals
    }

    fn cost_discount_announcement_fundable(
        &self,
        a: &Announcement,
        cost: Option<ManaCost>,
        count: u32,
    ) -> bool {
        let mut proposal = a.clone();
        if cost.is_some() {
            proposal.cost = cost;
        }
        proposal.declare_cost_discount_count(count);
        let source = proposal.item.source.expect("spell source");
        if self.announcement_requires_target_payment(&proposal)
            || source.card.has_target_cost_modifier()
        {
            let fund = |cost| {
                self.target_payment_fundable(&proposal, proposal.plan, cost, None, None, false)
            };
            return proposal
                .cost
                .map_or_else(|| proposal.cost_options().any(fund), fund);
        }
        let base = Self::announcement_base_cost(&proposal);
        let total = if source.card.x_symbols() != 0 {
            let Some(total) = self.scalar_x_total_with_symbols(
                proposal.item.controller,
                source.id,
                base,
                proposal.item.x.unwrap_or(0),
                source.card,
                proposal.payment_x_symbols(),
                &proposal.item.targets,
                Self::announcement_optional_reduction(&proposal),
            ) else {
                return false;
            };
            total
        } else {
            self.provisional_target_cost(&proposal, base)
        };
        proposal.total_cost = Some(total);
        let convoke = convoke::item_cost_potential(self, &proposal.item);
        proposal.initialize_cast_costs(convoke);
        let goal = self.funding_goal(&proposal);
        let mut world = FundingState::from_game_with_convoke(self, &goal, convoke);
        world.set_purpose(self.purpose_for_item(&proposal.item));
        world.set_payment_context(&proposal);
        world.reachable(&goal, &mut HashSet::new())
    }

    pub(super) fn announcement_cost_fundable(&self, a: &Announcement, cost: ManaCost) -> bool {
        let prohibited = self.prohibited_cast_values(a.item.controller);
        if !prohibited.is_empty()
            && a.item.kind == StackKind::Spell
            && (a.item.x.is_some() || a.item.source.is_some_and(|s| s.card.x_symbols() == 0))
            && prohibited.contains(&a.item.mana_value())
        {
            return false;
        }
        if a.independent_additional_mana().is_some()
            && a.item
                .cast
                .is_some_and(|cast| cast.additional_cost_route.is_none())
            || a.cost.is_none() && a.has_phyrexian_spell_cost()
        {
            // A total may be shared by two branches with different nonmana costs.
            return a.cost_options().enumerate().any(|(index, amount)| {
                amount == cost && self.announcement_cost_choice_fundable(a, index)
            });
        }
        if a.needs_kicker() {
            let card = a.item.source.expect("spell announcement source").card;
            return card.kicker_selections().any(|slots| {
                self.kicker_proposal(a, slots)
                    .is_some_and(|proposal| self.announcement_cost_fundable(&proposal, cost))
            });
        }
        if let Some(minimum) = a.kicker_x_minimum() {
            if let Some(x) = a.item.x {
                if x < minimum {
                    return false;
                }
            } else {
                let mut probe = a.clone();
                probe.cost = Some(cost);
                probe.item.x = Some(minimum);
                probe.plan = self.chosen_x_target_plan(&probe, minimum);
                if self.announcement_cost_fundable(&probe, cost) {
                    return true;
                }
                let source = a.item.source.expect("variable kicker source");
                // A permanent with no printed X and no cast targets has a fixed mana value and a monotonically increasing price.
                if source.card.x_symbols() == 0
                    && matches!(
                        source.card.effect(),
                        Effect::Creature(..) | Effect::Permanent
                    )
                {
                    return false;
                }
                probe.item.x = None;
                probe.plan = a.plan;
                return !self
                    .scalar_x_intervals_with_announcement(
                        a.item.controller,
                        source.id,
                        source.card,
                        Some(&probe),
                    )
                    .is_empty();
            }
        }
        if let Some(fundable) = self.defiler_completion_fundable(a, cost) {
            return fundable;
        }
        if a.item.kind == StackKind::Spell
            && (a.cost_discount_count().is_some()
                || a.printed_additional_cost()
                    .is_some_and(|spec| spec.kind.generic_reduction_per_card().is_some()))
        {
            return a.cost_discount_count().map_or_else(
                || {
                    (0..=self.cost_discount_limit(
                        a.printed_additional_cost().expect("discount cost").kind,
                        a.item.controller,
                        a.item.source.expect("spell source").id,
                    ))
                        .any(|count| self.cost_discount_announcement_fundable(a, Some(cost), count))
                },
                |count| self.cost_discount_announcement_fundable(a, Some(cost), count),
            );
        }
        if a.item.kind == StackKind::Spell
            && a.additional_cost().is_some_and(|s| {
                matches!(
                    s.kind,
                    EffectChoiceKind::BeholdMany(_) | EffectChoiceKind::BeholdAndExile
                )
            })
        {
            return self.behold_announcement_fundable(a, cost);
        }
        if a.needs_behold() {
            return self.behold_intent_fundable(a, false) || self.behold_intent_fundable(a, true);
        }
        if a.needs_waterbend_cost() {
            return self.waterbend_cost_fundable(a, false) || self.waterbend_cost_fundable(a, true);
        }
        if a.item.kind == StackKind::Spell && self.announcement_requires_target_payment(a) {
            return self.target_payment_announcement_fundable(a, cost);
        }
        if !self.exact_x_targets_fundable(a, None, false) {
            return false;
        }
        if a.item.kind == StackKind::Spell && a.tap_payment().is_some() {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            proposal.plan = self.target_spec(&proposal.item);
            return self
                .target_proposal_total(
                    &proposal,
                    Self::announcement_base_cost(&proposal),
                    proposal.plan,
                    None,
                    false,
                    Self::announcement_optional_reduction(&proposal),
                )
                .is_some_and(|total| self.waterbend_spell_total_fundable(&proposal, total));
        }
        if matches!(
            a.item.kind,
            StackKind::ActivatedAbility { ability }
                if matches!(
                    a.item.source.expect("activation source").card.activation(ability).program.first(),
                    Some(Instruction::WaterbendXCost { .. }),
                )
        ) {
            let mut proposal = a.clone();
            proposal.total_cost = Some(cost);
            return self.activation_packet_fundable(&proposal);
        }
        if a.source_mana_alternative().is_some()
            || a.independent_additional_mana().is_some()
                && !a.item.cast.is_some_and(|cast| cast.method.is_harmonize())
        {
            return self.behold_announcement_fundable(a, cost);
        }
        if a.blight_x_cost() {
            return self.blight_x_cost_fundable(a, cost, a.item.x.unwrap_or(0));
        }
        if a.nonmana_x() {
            if a.item.kind == StackKind::Spell {
                return a.item.x.is_some() && self.behold_announcement_fundable(a, cost);
            }
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            proposal.plan = self.target_spec(&proposal.item);
            if proposal.item.x.is_none()
                || !self.item_targets_available(&proposal.item, proposal.plan)
            {
                return false;
            }
            proposal.cast_costs.get_or_insert_with(Default::default);
            proposal.initialize_cast_costs(false);
            return self.activation_packet_fundable(&proposal);
        }
        if let StackKind::ActivatedAbility { ability } = a.item.kind
            && a.item
                .source
                .expect("activation source")
                .card
                .activation(ability)
                .life_x_cost()
        {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            proposal.add_cast_cost_clause(CastCostClause::Life(a.item.x.unwrap_or(0)));
            proposal.initialize_cast_costs(false);
            return self.activation_packet_fundable(&proposal);
        }
        if matches!(
            a.limited_cast_permission.as_deref(),
            Some(
                LimitedCastPermission::LinkedExilePaid(_) | LimitedCastPermission::PaidGraveyard(_)
            )
        ) {
            let source = a.item.source.expect("linked cast source");
            return (a.item.cast.unwrap().method != CastMethod::Normal
                || self.spell_cost_option_available_for_definition(
                    a.item.controller,
                    source.id,
                    cost,
                    source.card,
                ))
                && self.behold_announcement_fundable(a, cost);
        }
        if a.item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Free)
            || a.ordered_origin_counter_cost().is_some()
        {
            // Source-linked counter payments supplement all other costs. The
            // complete ordered context reserves them during initial preflight.
            return self.behold_announcement_fundable(a, cost);
        }
        if a.kicker_x_minimum().is_some()
            || a.item.cast.is_some_and(|cast| cast.kicker == Some(true))
                && a.item
                    .source
                    .is_some_and(|source| source.card.kicker_additional_cost().is_some())
        {
            return self.behold_announcement_fundable(a, cost);
        }
        if a.self_graveyard_cast_cost().is_some() {
            return self.self_graveyard_announcement_fundable(a, cost);
        }
        if a.exile_play_surcharge() > 0 {
            let source = a.item.source.expect("surcharged spell source");
            if a.item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Normal)
                && !self.spell_cost_option_available(
                    a.item.controller,
                    source.id,
                    a.cost_before_exile_play_surcharge(cost),
                )
            {
                return false;
            }
            if source.card.has_target_cost_modifier() {
                return self.announcement_target_fundable(a, None, Some(cost), None, None, false);
            }
        }
        if a.exile_play_surcharge() > 0
            || a.item
                .cast
                .is_some_and(|cast| matches!(cast.method, CastMethod::Warp | CastMethod::Foretell))
                && (a.payment_x_symbols() > 0
                    || a.foretold_face.is_some()
                    || a.item
                        .source
                        .is_some_and(|source| source.card.mana_additional_alternative().is_some()))
        {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            if let Some(x) = proposal.item.x {
                let source = proposal
                    .item
                    .source
                    .expect("variable alternative cost source");
                let Some(total) = self.scalar_x_total_with_symbols(
                    proposal.item.controller,
                    source.id,
                    Self::announcement_base_cost(&proposal),
                    x,
                    source.card,
                    proposal.payment_x_symbols(),
                    &proposal.item.targets,
                    Self::announcement_optional_reduction(&proposal),
                ) else {
                    return false;
                };
                proposal.total_cost = Some(total);
            }
            return self.behold_announcement_fundable(&proposal, cost);
        }
        if a.has_ordered_life_cost()
            || a.has_ordered_origin_payment()
            || matches!(
                a.limited_cast_permission.as_deref(),
                Some(LimitedCastPermission::LinkedExilePaid(grant))
                    if grant.spend_any_mana || matches!(grant.usage,
                        Some(linked_source_casts::LinkedExilePaidUse::Collection { .. } | linked_source_casts::LinkedExilePaidUse::Class { .. } | linked_source_casts::LinkedExilePaidUse::ControlledAllowance(_)))
            )
            || a.item.cast.is_some_and(|cast| {
                cast.method.is_mayhem()
                    || matches!(
                        cast.method,
                        CastMethod::Foretell
                            | CastMethod::Disturb
                            | CastMethod::GrantedFixedFlashback(_)
                    )
            })
        {
            // These routes must preflight the actual alternative and its
            // additional costs instead of inferring them from the printed cost.
            return self.behold_announcement_fundable(a, cost);
        }
        if a.item.cast.is_some_and(|c| c.method.is_harmonize()) {
            let mut selected = a.clone();
            selected.cost = Some(cost);
            if let Some(object) = selected.harmonizer {
                return self.harmonize_choice_fundable(&selected, object);
            }
            if self.harmonize_choice_fundable(&selected, None) {
                return true;
            }
            return (0..self.state.objects.len()).any(|id| {
                self.harmonize_choice_fundable(&selected, Some(self.object_ref(id as CardId)))
            });
        }
        if a.item.kind == StackKind::Spell
            && a.item
                .source
                .expect("spell source")
                .card
                .behold_cast()
                .is_some()
        {
            return self.behold_announcement_fundable(a, cost);
        }
        if let StackKind::ActivatedAbility { ability } = a.item.kind
            && (Self::activation_target_sensitive(
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                ability,
            ) || self.item_has_equipment_activation_target_discount(&a.item))
        {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            return self.announcement_activation_target_fundable(&proposal, None, false);
        }
        if a.item.kind == StackKind::Spell
            && a.item
                .source
                .expect("spell source")
                .card
                .has_target_cost_modifier()
        {
            return self.announcement_target_fundable(a, None, Some(cost), None, None, false);
        }
        if a.flashback_counter_x() {
            let (Some(x), Some(spec), Some(source)) =
                (a.item.x, a.counter_cost_spec(), a.item.source)
            else {
                return false;
            };
            let Some(total) = self.scalar_x_total_with_symbols(
                a.item.controller,
                source.id,
                cost,
                x,
                source.card,
                0,
                &a.item.targets,
                Self::announcement_optional_reduction(a),
            ) else {
                return false;
            };
            return self.counter_cost_fundable(
                FundingGoal {
                    actor: a.item.controller,
                    required: total.colored,
                    generic: total.generic,
                    reserve: None,
                    source: None,
                },
                self.purpose_for_item(&a.item),
                spec,
                a.creature_counter_cost
                    .as_deref()
                    .map_or(&[], Vec::as_slice),
            );
        }
        if a.item
            .cast
            .is_some_and(|c| c.method == CastMethod::Flashback)
            && let Some(spec) = a
                .item
                .source
                .expect("cost announcement has object source")
                .card
                .flashback_additional()
        {
            let Some(cost) = self.reduced_spell_cost(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                cost,
            ) else {
                return false;
            };
            let goal = FundingGoal {
                actor: a.item.controller,
                required: cost.colored,
                generic: cost.generic,
                reserve: None,
                source: None,
            };
            let purpose = self.purpose_for_item(&a.item);
            if matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::TapPermanents(_)
                    | EffectChoiceKind::ReturnSnowLands(_)
                    | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                    | EffectChoiceKind::ExileGraveyardCards(_)
                    | EffectChoiceKind::ExileHandCardsOfColor { .. }
                    | EffectChoiceKind::DiscardCards(_)
                    | EffectChoiceKind::DiscardXCards(Some(_))
                    | EffectChoiceKind::ExileGraveyardSymbols { .. }
            ) {
                return self.group_cost_fundable(
                    goal,
                    purpose,
                    spec,
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .object,
                    &[],
                );
            }
            return self.state.objects.iter().enumerate().any(|(id, _)| {
                let candidate = self.object_ref(id as CardId);
                self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .object,
                    candidate,
                ) && self.can_fund_for(
                    FundingGoal {
                        reserve: Some((candidate, spec)),
                        ..goal.clone()
                    },
                    purpose,
                )
            });
        }
        if a.graveyard_origin_counter_cost().is_some() {
            let Some(cost) = self.reduced_spell_cost(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                cost,
            ) else {
                return false;
            };
            return self.counter_cost_fundable(
                FundingGoal {
                    actor: a.item.controller,
                    required: cost.colored,
                    generic: cost.generic,
                    reserve: None,
                    source: None,
                },
                self.purpose_for_item(&a.item),
                Self::creature_counter_spec(a.graveyard_origin_counter_cost().unwrap()),
                a.creature_counter_cost
                    .as_ref()
                    .map_or(&[], |v| v.as_slice()),
            );
        }
        if a.item.kind == StackKind::Spell
            && a.item.cast.is_some_and(|c| {
                matches!(
                    c.method,
                    CastMethod::Free
                        | CastMethod::Plot
                        | CastMethod::Miracle
                        | CastMethod::ResolutionAlternative
                        | CastMethod::Madness
                        | CastMethod::Airbend
                        | CastMethod::GrantedZeroFlashback
                )
            })
        {
            let definition = a
                .item
                .source
                .expect("cost announcement has object source")
                .card;
            let base = Self::with_kicker_cost(
                Self::with_offspring_cost(
                    cost,
                    definition,
                    a.item.cast.is_some_and(|c| c.offspring == Some(true)),
                ),
                definition,
                a.item.cast.as_ref(),
            );
            if definition.has_bargain() {
                return match a.item.cast.and_then(|c| c.bargain) {
                    Some(true) => self.bargain_cost_fundable(
                        a.item.controller,
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .id,
                        base,
                        a.additional,
                    ),
                    Some(false) => self.bargain_cost_fundable(
                        a.item.controller,
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .id,
                        base,
                        None,
                    ),
                    None => self.initial_bargain_fundable(
                        a.item.controller,
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .id,
                        base,
                    ),
                };
            }
            if definition.collect_evidence_cost().is_some() {
                return match a.item.cast.and_then(|c| c.evidence) {
                    Some(collect) => self.evidence_cast_fundable(
                        a.item.controller,
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .id,
                        base,
                        collect,
                    ),
                    None => {
                        self.evidence_cast_fundable(
                            a.item.controller,
                            a.item
                                .source
                                .expect("cost announcement has object source")
                                .id,
                            base,
                            false,
                        ) || self.evidence_cast_fundable(
                            a.item.controller,
                            a.item
                                .source
                                .expect("cost announcement has object source")
                                .id,
                            base,
                            true,
                        )
                    }
                };
            }
            let Some(total) = self.spell_total_for_traits(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                base,
                definition,
                spell_costs::SpellCostTraits::from_item(&a.item),
            ) else {
                return false;
            };
            if definition.mana_additional_alternative().is_some()
                && Some(cost) != a.fixed_alternative_cost()
            {
                return self.can_fund_for(
                    FundingGoal {
                        actor: a.item.controller,
                        required: total.colored,
                        generic: total.generic,
                        reserve: None,
                        source: None,
                    },
                    self.purpose_for_item(&a.item),
                );
            }
            return self.announcement_spell_total_fundable(a, total, None);
        }
        if a.item.cast.is_some_and(|c| {
            matches!(
                c.method,
                CastMethod::Sneak
                    | CastMethod::WebSlinging
                    | CastMethod::BeamMeUp
                    | CastMethod::BeamMeUpGranted(_)
            ) || c.method.pays_life_for_mana_value()
        }) {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            proposal.cast_costs = Some(Box::default());
            proposal.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
            let goal = self.funding_goal(&proposal);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                convoke::item_potential(self, &a.item),
            );
            world.set_purpose(self.purpose_for_item(&a.item));
            world.set_payment_context(&proposal);
            return world.reachable(&goal, &mut HashSet::new());
        }
        if a.item.kind == StackKind::Spell
            && !self.spell_cost_option_available(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                cost,
            )
        {
            return false;
        }
        if a.item.kind == StackKind::Spell
            && (a.payment_x_symbols() > 0
                || a.item
                    .source
                    .expect("spell cost has a source")
                    .card
                    .x_symbols()
                    > 0)
        {
            return a.item.x.is_some_and(|x| {
                let mut proposal = a.clone();
                proposal.cost = Some(cost);
                let source = a.item.source.expect("spell announcement source");
                self.scalar_x_total_with_symbols(
                    a.item.controller,
                    source.id,
                    Self::announcement_base_cost(&proposal),
                    x,
                    source.card,
                    a.payment_x_symbols(),
                    &a.item.targets,
                    Self::announcement_optional_reduction(a),
                )
                .is_some_and(|total| self.announcement_spell_total_fundable(a, total, None))
            });
        }
        if a.item
            .source
            .expect("cost announcement has object source")
            .card
            .has_target_cost_modifier()
            && a.item.kind == StackKind::Spell
        {
            return self.announcement_target_fundable(a, None, Some(cost), None, None, false);
        }
        if a.item.kind == StackKind::Spell
            && a.item
                .source
                .expect("cost announcement has object source")
                .card
                .collect_evidence_cost()
                .is_some()
        {
            return self.evidence_cast_fundable(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                cost,
                a.item.cast.is_some_and(|c| c.evidence == Some(true)),
            );
        }
        if a.item.kind == StackKind::Spell
            && a.item
                .source
                .expect("cost announcement has object source")
                .card
                .has_bargain()
        {
            return self.bargain_cost_fundable(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                cost,
                a.additional,
            );
        }
        match a.item.kind {
            StackKind::Spell => self.spell_can_fund_for_purpose(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                Self::with_kicker_cost(
                    Self::with_offspring_cost(
                        cost,
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .card,
                        a.item.cast.is_some_and(|c| c.offspring == Some(true)),
                    ),
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .card,
                    a.item.cast.as_ref(),
                ),
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                self.purpose_for_item(&a.item),
            ),
            StackKind::ActivatedAbility { ability } => self.activation_can_fund(
                FundingGoal {
                    reserve: None,
                    actor: a.item.controller,
                    required: cost.colored,
                    generic: cost.generic,
                    source: Some((
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .object,
                        ability,
                        a.counter_payment.clone(),
                        a.item
                            .source
                            .expect("cost announcement has object source")
                            .card,
                        a.item.borrowed_slot,
                        a.activation_cost_route,
                    )),
                },
                a.additional_cost(),
            ),
            StackKind::TriggeredAbility { .. }
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedSacrifice
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. }
            | StackKind::DelayedManifestDread
            | StackKind::DelayedWarpExile
            | StackKind::InherentRule { .. }
            | StackKind::SiegeDefeat => false,
        }
    }
    pub(super) fn funding_goal(&self, announcement: &Announcement) -> FundingGoal {
        if announcement.activation_cost_route.replaces_printed_cost() {
            // Preserve modifiers applied to the replacement and any selected
            // discard. The printed source costs are no longer obligations.
            let cost = announcement
                .total_cost
                .or(announcement.cost)
                .expect("selected equip route");
            return FundingGoal {
                actor: announcement.item.controller,
                required: cost.colored,
                generic: cost.generic,
                reserve: if announcement.activation_cost_route == ActivationCostRoute::DiscardCard {
                    self.announcement_reserve(announcement)
                } else {
                    None
                },
                source: None,
            };
        }
        match announcement.item.kind {
            StackKind::Spell => {
                let cost = announcement
                    .convoke
                    .as_ref()
                    .map(|f| f.remaining)
                    .or(announcement.total_cost)
                    .unwrap_or_else(|| {
                        if announcement.payment_x_symbols() > 0
                            || announcement
                                .item
                                .source
                                .expect("cost announcement has object source")
                                .card
                                .x_symbols()
                                > 0
                        {
                            return self
                                .scalar_x_total(
                                    announcement.item.controller,
                                    announcement
                                        .item
                                        .source
                                        .expect("cost announcement has object source")
                                        .id,
                                    Self::announcement_base_cost(announcement),
                                    announcement.item.x.unwrap_or(0),
                                )
                                .expect("validated scalar cost");
                        }
                        self.provisional_target_cost(
                            announcement,
                            Self::announcement_base_cost(announcement),
                        )
                    });
                let required = cost.colored;
                let generic = cost.generic;
                FundingGoal {
                    reserve: self.announcement_reserve(announcement),
                    actor: announcement.item.controller,
                    required,
                    generic,
                    source: None,
                }
            }
            StackKind::ActivatedAbility { ability } => {
                let cost = announcement
                    .total_cost
                    .or(announcement.cost)
                    .unwrap_or_else(|| {
                        announcement.cost_options().next().expect("activation cost")
                    });
                FundingGoal {
                    reserve: self.announcement_reserve(announcement),
                    actor: announcement.item.controller,
                    required: cost.colored,
                    generic: cost.generic,
                    source: (!announcement.ordered_craft() || !announcement.craft_source_paid())
                        .then_some((
                            announcement
                                .item
                                .source
                                .expect("cost announcement has object source")
                                .object,
                            ability,
                            announcement.counter_payment.clone(),
                            announcement
                                .item
                                .source
                                .expect("cost announcement has object source")
                                .card,
                            announcement.item.borrowed_slot,
                            announcement.activation_cost_route,
                        )),
                }
            }
            StackKind::TriggeredAbility { .. }
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedSacrifice
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. }
            | StackKind::DelayedManifestDread
            | StackKind::DelayedWarpExile
            | StackKind::InherentRule { .. }
            | StackKind::SiegeDefeat => unreachable!(),
        }
    }
    /// Complete coupled allocation constraints after every nonmana selection.
    pub fn mana_payment_domain(&self) -> Option<ManaPaymentDomain> {
        if matches!(
            self.state.pending,
            Pending::AttackPayment { .. } | Pending::BlockPayment { .. }
        ) {
            let request = self.state.combat_payment.as_ref()?;
            let mut available = self.available_mana(request.player, mana_lots::Purpose::Other);
            for lot in self.mana_lots(request.player) {
                if lot.quality.restriction == ManaRestrictionView::Nongeneric {
                    for (amount, held) in available.iter_mut().zip(lot.amounts) {
                        *amount -= u32::try_from(held).expect("subset of concrete mana pool");
                    }
                }
            }
            return (self.enlist_payable_in(self, request.player)
                && payable(
                    available.map(u128::from),
                    [0; 6],
                    u64::from(request.generic),
                ))
            .then_some(ManaPaymentDomain {
                available,
                required: [0; 6],
                generic: request.generic,
                additional_generic: 0,
                snow: None,
                snow_as_any_color: None,
                nongeneric: None,
            });
        }
        if !matches!(
            self.state.pending,
            Pending::PayCosts { .. }
                | Pending::Convoke { .. }
                | Pending::Improvise { .. }
                | Pending::Delve { .. }
                | Pending::Waterbend { .. }
                | Pending::CreatureTapPayment { .. }
        ) {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
        if a.cast_costs.as_ref().is_some_and(|c| {
            c.mana_closed
                && c.active
                    .is_none_or(|i| c.clauses[usize::from(i)].clause != CastCostClause::Mana)
        }) && !matches!(
            self.state.pending,
            Pending::Convoke { .. }
                | Pending::Improvise { .. }
                | Pending::Delve { .. }
                | Pending::Waterbend { .. }
                | Pending::CreatureTapPayment { .. }
        ) {
            return None;
        }
        let purpose = self.purpose_for_item(&a.item);
        let pool = self.available_mana(a.item.controller, purpose);
        let goal = self.funding_goal(a);
        let snow = goal.snow_cost();
        let symbols = a
            .convoke
            .as_ref()
            .map_or(goal.required, |f| f.remaining.colored);
        let adjusted = if let Some(frame) = &a.convoke {
            if matches!(a.item.kind, StackKind::ActivatedAbility { .. })
                && (!goal.activation_life_payable(self) || !goal.source_sacrifice_payable(self))
            {
                return None;
            }
            if !self.tap_contributors_valid(a) {
                return None;
            }
            if a.cast_costs.is_some() {
                let mut world = self.cast_cost_world(a);
                world.mark_mana_clause_paid();
                if !world.cost_completion() {
                    return None;
                }
            }
            cast_origins::payment_requirements(
                self,
                a.item.controller,
                self.purpose_for_item(&a.item),
                frame.remaining.colored,
                frame.remaining.generic,
            )
        } else {
            let mut state = FundingState::from_game(self, &goal);
            state.mark_mana_clause_paid();
            if !goal.activation_life_payable(&state)
                || !state.obligations(&goal)
                || !state.reserved_costs_payable(&goal)
                || !state
                    .contributors
                    .as_ref()
                    .is_none_or(|c| c.payable(&state))
                || !state.cost_completion()
                || !activation_counter_placement_payable(&state, &goal)
                || !source_exile_payable(&state, &goal)
                || a.cast_costs.is_none() && a.evidence.as_ref().is_some_and(|e| !e.complete)
            {
                return None;
            }
            cast_origins::payment_requirements(
                self,
                a.item.controller,
                self.purpose_for_item(&a.item),
                goal.required,
                goal.generic,
            )
        };
        let lots = self.mana_lots(a.item.controller);
        let cast_origins::PaymentRequirements { required, generic } = adjusted;
        if !mana_requirements_payable(
            self,
            a.item.controller,
            purpose,
            pool.map(u128::from),
            lots,
            adjusted,
            (symbols, snow),
        ) || !snow_payable(pool.map(u128::from), required, generic, snow, lots, purpose)
        {
            return None;
        }
        let mut domain = ManaPaymentDomain {
            nongeneric: None,
            available: pool,
            required,
            generic: generic.min(u64::from(u32::MAX)) as u32,
            additional_generic: generic.saturating_sub(u64::from(u32::MAX)),
            snow: (snow != 0).then(|| SnowPaymentConstraint {
                required: snow,
                available: mana_lots::available_snow(lots, purpose)
                    .map(|amount| u32::try_from(amount).expect("subset of concrete mana pool")),
            }),
            snow_as_any_color: (required[..5] != [0; 5]
                && cast_origins::spends_snow_as_any_color(self, a.item.controller, purpose))
            .then(|| {
                mana_lots::available_snow(lots, purpose)
                    .map(|amount| u32::try_from(amount).expect("subset of concrete mana pool"))
            }),
        };
        if let Some(supply) = payment_symbols::Supply::eligible(pool.map(u128::from), lots, purpose)
        {
            supply.constrain(&mut domain, symbols);
        }
        Some(domain)
    }
    pub(super) fn additional_life_route_fundable(&self, announcement: &Announcement) -> bool {
        let mut proposal = announcement.clone();
        proposal.additional_life = true;
        if proposal.cast_costs.as_ref().is_some_and(|c| c.mana_closed) {
            return self.cast_cost_world(&proposal).cost_completion();
        }
        let goal = self.funding_goal(&proposal);
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &proposal.item),
        );
        world.set_purpose(self.purpose_for_item(&proposal.item));
        world.set_payment_context(&proposal);
        world.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn mana_parent_fundable(
        &self,
        external: Option<ObjectRef>,
        payment: Option<Mana>,
    ) -> bool {
        let Some(announcement) = self.state.announcing.as_ref() else {
            return true;
        };
        if !self.has_mana_parent(announcement) {
            return true;
        }
        let Some(object) = external.filter(|_| payment.is_none()) else {
            return self.mana_total_parent_fundable(announcement, payment);
        };
        let mut child = announcement.clone();
        if let Some(spec) = child.additional_cost()
            && let EffectChoiceKind::TapPermanents(amount) = spec.kind.payment_kind()
        {
            let group = child.additional_group.get_or_insert_default();
            if group.len() >= amount as usize || group.contains(&object) {
                return false;
            }
            group.push(object);
            child.additional = (group.len() == amount as usize).then_some(object);
        } else {
            child.additional = Some(object);
        }
        self.mana_total_parent_fundable(&child, payment)
    }
    pub(super) fn locked_spell_total_fundable(
        &self,
        announcement: &Announcement,
        total: ManaCost,
    ) -> bool {
        let mut proposed = announcement.clone();
        proposed.total_cost = Some(total);
        let goal = self.funding_goal(&proposed);
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &proposed.item),
        );
        world.set_purpose(self.purpose_for_item(&proposed.item));
        world.set_payment_context(&proposed);
        world.reachable(&goal, &mut HashSet::new())
    }

    pub(super) fn activation_total_fundable(&self, candidate: &Announcement) -> bool {
        self.activation_packet_fundable(candidate)
            && (candidate.production.is_none() || self.mana_total_parent_fundable(candidate, None))
    }
    fn has_mana_parent(&self, child: &Announcement) -> bool {
        self.state.mana_announcement_stack.is_some()
            || child
                .mana_output
                .as_ref()
                .and_then(|o| o.resume.as_deref())
                .is_some_and(|pending| self.guided_mana_goal(pending).is_some())
    }
    fn mana_total_parent_fundable(&self, child: &Announcement, payment: Option<Mana>) -> bool {
        if !self.has_mana_parent(child) {
            return true;
        }
        let frames = self
            .state
            .mana_announcement_stack
            .as_deref()
            .map_or(&[][..], |frames| frames.as_slice());
        let goal = self.funding_goal(child);
        let quality = self
            .state
            .mana_lots
            .as_ref()
            .and_then(|m| m.announcement_quality.as_ref())
            .map(|(_, q)| q);
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(self.purpose_for_item(&child.item));
        state.set_payment_context(child);
        state.set_funding_continuation(child, frames, quality);
        if let Some(payment) = payment {
            // This is completion of an existing CR602 announcement. It must not
            // pass through moves(), which enumerates only new legal activations
            // and correctly excludes every active mana-ability instance.
            state.obligations(&goal)
                && state.reserved_costs_payable(&goal)
                && source_exile_payable(&state, &goal)
                && activation_counter_placement_payable(&state, &goal)
                && state.complete_funding_continuation_for(&goal, Some(payment))
        } else {
            state.reachable_with_evidence(
                &goal,
                child.evidence.as_ref().map(|e| e.threshold),
                &mut HashSet::new(),
            )
        }
    }
    /// Initial acquired nonmana activations need the immutable packet's origin
    /// before any live announcement exists. Reuse the full cost context so
    /// source use, target totals and additional witnesses stay in one world.
    pub(super) fn activation_packet_fundable(&self, candidate: &Announcement) -> bool {
        let goal = self.funding_goal(candidate);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(self.purpose_for_item(&candidate.item));
        world.set_payment_context(candidate);
        if goal.generic == 0
            && goal.required == [0; 6]
            && candidate.activation_generic_increase == 0
            && goal
                .source
                .as_ref()
                .is_some_and(|(_, index, _, definition, ..)| {
                    !definition.activation(*index).cost.mana_component
                })
        {
            // A full proposal still has no mana-ability window when its total
            // contains only nonmana costs. Complete those costs in this world.
            return goal.activation_life_payable(&world)
                && world.obligations(&goal)
                && world.reserved_costs_payable(&goal)
                && world.cost_completion();
        }
        world.reachable_with_evidence(
            &goal,
            candidate.evidence.as_ref().map(|row| row.threshold),
            &mut HashSet::new(),
        )
    }
    pub(super) fn waterbend_cost_fundable(&self, announcement: &Announcement, pay: bool) -> bool {
        let mut proposal = announcement.clone();
        proposal.item.cast.as_mut().unwrap().waterbend = Some(pay);
        proposal
            .cost_options()
            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }
    pub(super) fn waterbend_spell_total_fundable(
        &self,
        announcement: &Announcement,
        total: ManaCost,
    ) -> bool {
        let mut proposal = announcement.clone();
        proposal.total_cost = Some(total);
        let convoke = convoke::item_cost_potential(self, &proposal.item);
        proposal.initialize_cast_costs(convoke);
        let goal = self.funding_goal(&proposal);
        let mut world = FundingState::from_game_with_convoke(self, &goal, convoke);
        world.set_purpose(self.purpose_for_item(&proposal.item));
        world.set_payment_context(&proposal);
        world.reachable(&goal, &mut HashSet::new())
    }
    pub(super) fn mana_packet_fundable(
        &self,
        packet: &SpellView,
        counters: Counters,
        production: Mana,
    ) -> bool {
        let quality = self.announced_mana_quality(packet, Some(production));
        let candidate = self.payment_announcement(packet.clone(), counters, Some(production), None);
        let parents = self.deferred_mana_parents();
        if !parents.is_empty()
            && candidate.additional_cost().is_some_and(|spec| {
                matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
            })
        {
            // During a parent payment, this family is enumerated by exact
            // FundingMoves, including deferred mana components. An unselected
            // packet has no external witness to project into its continuation;
            // it must not invent output or spend an ancestor's reserved tap.
            return false;
        }
        self.mana_cost_routes_fundable(candidate, &parents, quality.as_ref().map(|(_, q)| q))
    }
    fn mana_cost_routes_fundable(
        &self,
        mut candidate: Announcement,
        parents: &[mana_announcements::ManaAnnouncement],
        quality: Option<&mana_lots::Quality>,
    ) -> bool {
        (0..candidate.cost_options().count()).any(|slot| {
            candidate.select_cost(slot);
            candidate
                .untargeted_activation_totals()
                .into_iter()
                .flatten()
                .any(|total| {
                    candidate.total_cost = Some(total);
                    if candidate
                        .additional_cost()
                        .is_some_and(|spec| spec.kind == EffectChoiceKind::Forage)
                    {
                        ForageRoute::MANA_COST_ROUTES.into_iter().any(|route| {
                            candidate.forage = Some(Box::new(forage::ForageSelection {
                                route: Some(route),
                                selected: Vec::new(),
                                skip_to: 0,
                            }));
                            self.deferred_mana_fundable(&candidate, parents, quality)
                        })
                    } else {
                        self.deferred_mana_fundable(&candidate, parents, quality)
                    }
                })
        })
    }
    fn deferred_mana_fundable(
        &self,
        candidate: &Announcement,
        parents: &[mana_announcements::ManaAnnouncement],
        quality: Option<&mana_lots::Quality>,
    ) -> bool {
        if candidate
            .item
            .mana_activation_key()
            .is_some_and(|key| self.active_mana_activation_keys().contains(&key))
        {
            return false;
        }
        let goal = self.funding_goal(candidate);
        // A payment cannot untap an exact source for an ancestor's pending
        // tap cost. Reject this child before searching ways to pay for it.
        if let Some((source, ..)) = goal.source.as_ref()
            && goal.reserves_source_tap(*source)
            && parents.iter().any(|frame| {
                self.funding_goal(&frame.announcement)
                    .reserves_source_tap(*source)
            })
        {
            return false;
        }
        // The indexed fallback can propose the same activation without a
        // FundingMove. Test its selected, locked cost against the same spell.
        if let [parent] = parents
            && parent.announcement.item.kind == StackKind::Spell
            && parent.announcement.cast_costs.is_none()
            // Spell tap payments (including waterbend) live on the
            // announcement, not the activation source in FundingGoal.
            && parent.announcement.tap_payment().is_none()
            && candidate.activation_cost_route == ActivationCostRoute::Printed
            && goal.requires_mana()
        {
            let spell = self.funding_goal(&parent.announcement);
            let state = FundingState::from_game_with_convoke(
                self,
                &spell,
                self.item_convoke(&parent.announcement.item),
            );
            if state.tap_input_deficit(&spell, &goal, candidate.production.unwrap_or_default()) {
                return false;
            }
        }
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(self.purpose_for_item(&candidate.item));
        world.set_payment_context(candidate);
        world.set_funding_continuation(candidate, parents, quality);
        world.reachable_with_evidence(
            &goal,
            candidate.evidence.as_ref().map(|row| row.threshold),
            &mut HashSet::new(),
        )
    }
    fn visit_deferred_indexed_mana(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let Some(actor) = self.semantic_actor() else {
            return false;
        };
        let parents = self.deferred_mana_parents();
        if parents.is_empty() {
            return false;
        }
        for (id, object) in self.state.objects.iter().enumerate() {
            let id = id as CardId;
            if self.named_activation_generic_increase(id) != 0
                && (self.visit_intrinsic_mana(id, actor, emit)
                    || self.visit_granted_mana(id, actor, emit))
            {
                return true;
            }
            if self.visit_borrowed_activations(id, actor, false, &mut |action| {
                matches!(
                    action,
                    Action::AnnounceBorrowedMana { .. }
                        | Action::AnnounceGraveyardBorrowedMana { .. }
                        | Action::AnnounceInheritedMana { .. }
                ) && emit(action)
            }) || self.visit_self_granted_activations(id, actor, false, &mut |action| {
                matches!(action, Action::AnnounceSelfGrantedMana { .. }) && emit(action)
            }) {
                return true;
            }
            for (index, ability) in object.card.activations().iter().enumerate() {
                let Some(production) = ability.mana_production() else {
                    continue;
                };
                // Selected external costs retain the existing incremental route;
                // this candidate path adds deferred payment of a mana component.
                if (!ability.cost.mana_component && self.named_activation_generic_increase(id) == 0)
                    || ability.cost.additional.is_some()
                    || object.card.legacy_subtype_mana_activation(index as u16)
                    || object.card.self_granted_activation_template(index as u16)
                    || !self.activation_cost_available(id, ability, index, actor, false)
                {
                    continue;
                }
                if auto_tap::limits::active() {
                    auto_tap::limits::hand_off();
                }
                let packet = self.activation_packet(actor, id, index as u16);
                let quality = self.announced_mana_quality(&packet, None);
                if self.visit_activation_counter_payments(
                    actor,
                    ability,
                    self.counter_amounts(id),
                    |counters| {
                        self.visit_activation_mana_outputs(
                            production,
                            id,
                            object.card,
                            index as u16,
                            |produced| {
                                let candidate = self.payment_announcement(
                                    packet.clone(),
                                    counters.clone(),
                                    Some(produced),
                                    None,
                                );
                                self.mana_cost_routes_fundable(
                                    candidate,
                                    &parents,
                                    quality.as_ref().map(|(_, q)| q),
                                ) && emit(Action::AnnounceMana {
                                    card: id,
                                    ability: index as u16,
                                    counter_payment: counters.clone(),
                                    production: produced,
                                })
                            },
                        )
                    },
                ) {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn visit_cost_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let announcement = self.state.announcing.as_ref().unwrap();
        if announcement.cast_costs.as_ref().is_some_and(|c| {
            c.mana_closed
                && c.active
                    .is_none_or(|i| c.clauses[usize::from(i)].clause != CastCostClause::Mana)
        }) {
            return false;
        }
        let goal = self.funding_goal(announcement);
        let convoke = self.item_convoke(&announcement.item);
        let mut state = FundingState::from_game_with_convoke(self, &goal, convoke);
        state.set_tap_payment(announcement.tap_payment());
        let mut done = false;
        let mut direct = state.clone();
        direct.mark_mana_clause_paid();
        if state.obligations(&goal)
            && state.reserved_costs_payable(&goal)
            && direct.cost_completion()
            && (announcement.cast_costs.is_some()
                || announcement.evidence.as_ref().is_none_or(|e| e.complete))
            && let Some(domain) = self.mana_payment_domain()
        {
            domain.representatives(|payment| {
                if !done && self.mana_parent_fundable(announcement.additional, Some(payment)) {
                    done = emit(Action::PayCosts { payment });
                }
            });
        }
        if done {
            return true;
        }
        // A public suppressed/linked provider may grant convoke only after an
        // additional cost. Let that cost be paid first; selecting the mana clause
        // still requires a complete payment with the grant actually available.
        let deferred_convoke = !convoke
            && announcement.item.kind == StackKind::Spell
            && convoke::item_potential(self, &announcement.item);
        if (deferred_convoke
            || delve::potential(self)
            || announcement
                .conspire
                .as_deref()
                .into_iter()
                .flatten()
                .any(|r| r.pay)
            || announcement.additional_cost().is_some_and(|s| {
                matches!(
                    s.kind,
                    EffectChoiceKind::BeholdMany(_) | EffectChoiceKind::BeholdAndExile
                )
            })
            || announcement
                .item
                .cast
                .is_some_and(|cast| cast.beheld == Some(true))
            || announcement
                .item
                .cast
                .is_some_and(|c| c.method.is_harmonize() || c.blight == Some(true))
            || announcement.ordered_craft()
            || announcement.nonmana_x()
            || announcement
                .cost_discount_count()
                .is_some_and(|count| count != 0)
            || announcement
                .additional_cost()
                .is_some_and(|s| matches!(s.kind.payment_kind(), EffectChoiceKind::BlightCost(_)))
            || announcement.has_compound_sneak_cost()
            || announcement.item.cast.is_some_and(|cast| {
                matches!(
                    cast.method,
                    CastMethod::WebSlinging | CastMethod::BeamMeUp | CastMethod::BeamMeUpGranted(_)
                )
            })
            || announcement.additional_cost().is_some_and(|cost| {
                cost.kind == EffectChoiceKind::ReturnTappedCreature
                    || cost.kind.uses_target_mana_value()
                    || evidence::threshold(cost).is_some()
            })
            || announcement.self_graveyard_cast_cost().is_some()
            || announcement.has_ordered_life_cost()
            || announcement.has_ordered_origin_payment()
            || announcement.ordered_origin_counter_cost().is_some()
            || announcement
                .additional_cost()
                .is_some_and(|s| s.kind.additional_life_payment().is_some()))
            && announcement
                .cast_costs
                .as_ref()
                .is_some_and(|c| !c.mana_closed)
            && state.cost_completion()
            && emit(Action::BeginOrderedCosts)
        {
            return true;
        }
        // Closing the mana window can precede a nonmana cost that restores
        // the grant. Individual artifact selections still require it live.
        let delving = self.item_delve(&announcement.item);
        let artifact = self.item_improvise(&announcement.item)
            || (announcement.item.kind == StackKind::Spell
                && announcement.cast_costs.is_some()
                && improvise::potential(
                    self,
                    announcement
                        .item
                        .source
                        .expect("cost announcement has object source")
                        .card,
                ));
        let activation_tap = announcement
            .tap_payment()
            .and_then(|payment| match payment.kind {
                waterbend::TapPaymentKind::Waterbend(amount)
                    if amount != 0 && goal.generic != 0 =>
                {
                    Some(Action::BeginWaterbend)
                }
                waterbend::TapPaymentKind::Waterbend(_) => None,
                waterbend::TapPaymentKind::Creatures if goal.generic != 0 => {
                    Some(Action::BeginCreatureTapPayment)
                }
                waterbend::TapPaymentKind::Creatures => None,
            });
        if (convoke || artifact || delving || activation_tap.is_some())
            && (if state.has_ordered_convoke() {
                state.cost_completion()
            } else {
                convoke::payable_in(
                    &state,
                    goal.actor,
                    state.live_mana_purpose(),
                    mana_lots::available(state.mana, &state.lots, state.live_mana_purpose()),
                    &state.lots,
                    goal.required,
                    goal.generic,
                    &state.convoke_masks(),
                )
            })
            && ((convoke && emit(Action::BeginConvoke))
                || (artifact && emit(Action::BeginImprovise))
                || (delving && emit(Action::BeginDelve))
                || activation_tap.is_some_and(&mut *emit))
        {
            return true;
        }
        // This also gates deferred indexed activations, which are enumerated
        // outside FundingState::mana_moves. Printed mana components and source
        // presence do not decide whether the locked total requires mana.
        if !state.mana_window_open(&goal) {
            return false;
        }
        // Acquired abilities can appear in both the exact funding moves and
        // the deferred packet fallback. Share one announcement set across the
        // two visitors, while retaining distinct actions and fallback-only
        // routes. Ordinary direct mana actions need no allocation here.
        let mut announced = Vec::new();
        let mut emit_once = |action: Action| {
            if matches!(
                action,
                Action::AnnounceMana { .. }
                    | Action::AnnounceGrantedMana { .. }
                    | Action::AnnounceGrantedManaTemplate { .. }
                    | Action::AnnounceBorrowedMana { .. }
                    | Action::AnnounceGraveyardBorrowedMana { .. }
                    | Action::AnnounceInheritedMana { .. }
                    | Action::AnnounceSelfGrantedMana { .. }
            ) {
                if announced.contains(&action) {
                    return false;
                }
                announced.push(action.clone());
            }
            emit(action)
        };
        if state.visit_spell_payment_moves(
            &goal,
            |next| {
                next.reachable_with_evidence(
                    &goal,
                    announcement.evidence.as_ref().map(|e| e.threshold),
                    &mut HashSet::new(),
                )
            },
            &mut emit_once,
        ) {
            return true;
        }
        self.visit_deferred_indexed_mana(&mut emit_once)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_face_up_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let request = self.face_up_payment().unwrap();
        if self.object_ref(request.object.card) != request.object
            || !self.on_battlefield(request.object.card)
            || self.state.objects[request.object.card as usize].controller != request.controller
            || !self.is_face_down(request.object)
        {
            return false;
        }
        let goal = FundingGoal {
            reserve: None,
            actor: request.controller,
            required: request.cost.colored,
            generic: request.cost.generic,
            source: None,
        };
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(mana_lots::Purpose::face_up(self, request.object));
        if !manifest::face_up_prohibited(self, request.object)
            && state.visit_available_payments(&goal, |payment| {
                emit(Action::PayFaceUp {
                    payment: concrete_payment(payment),
                })
            })
        {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            |step| {
                state.visit_applied_for(step, Some(&goal), &mut |next| {
                    next.reachable(&goal, &mut HashSet::new())
                })
            },
            emit,
        )
    }
    pub(super) fn visit_companion_payment(
        &self,
        player: Player,
        mut emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let goal = companions::goal(player);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(mana_lots::Purpose::Other);
        if world.visit_available_payments(&goal, |payment| {
            emit(Action::PayCompanion {
                payment: concrete_payment(payment),
            })
        }) {
            return true;
        }
        world.visit_distinct_actions(
            &goal,
            |step| {
                world.visit_applied_for(step, Some(&goal), &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::CompanionPayment { player })
                })
            },
            &mut emit,
        )
    }

    pub(super) fn can_fund_room_unlock(&self, request: RoomUnlockPaymentView) -> bool {
        let goal = request.goal();
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(mana_lots::Purpose::UnlockDoor);
        world.reachable_with_completion(&goal, None, &mut HashSet::new(), &mut |world| {
            request.source_is_current(world) && world.cost_completion()
        })
    }

    pub(super) fn visit_room_unlock_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let request = self
            .state
            .room_unlock_payment()
            .expect("Room unlock payment");
        if !request.source_is_current(self) {
            return false;
        }
        let goal = request.goal();
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(mana_lots::Purpose::UnlockDoor);
        if world.visit_available_payments(&goal, |payment| {
            emit(Action::PayRoomUnlock {
                payment: concrete_payment(payment),
            })
        }) {
            return true;
        }
        world.visit_distinct_actions(
            &goal,
            |step| {
                world.visit_applied_for(step, Some(&goal), &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::RoomUnlockPayment {
                        player: request.controller,
                    })
                })
            },
            emit,
        )
    }

    pub(super) fn plot_payment_fundable(&self, request: PlotPaymentView) -> bool {
        let goal = request.goal();
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(request.purpose());
        state.reachable_with_completion(&goal, None, &mut HashSet::new(), &mut |world| {
            request.source_is_current(world) && world.cost_completion()
        })
    }

    pub(super) fn visit_plot_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let request = self.plot_payment().unwrap();
        if !request.source_is_current(self) {
            return false;
        }
        let goal = request.goal();
        let state = FundingState::from_game(self, &goal);
        if state.visit_available_payments(&goal, |payment| {
            let payment = concrete_payment(payment);
            emit(if request.foretell {
                Action::PayForetell { payment }
            } else {
                Action::PayPlot { payment }
            })
        }) {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            |step| {
                state.visit_applied_for(step, Some(&goal), &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::PlotPayment {
                        player: request.controller,
                    })
                })
            },
            emit,
        )
    }
    pub(super) fn visit_resolution_life(
        &self,
        payer: Player,
        amount: i128,
        emit: &mut dyn FnMut(&FundingState<'_>) -> bool,
    ) -> bool {
        let goal = FundingGoal {
            actor: payer,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        FundingState::from_game(self, &goal).visit_life_payment(payer, amount, &[], emit)
    }

    pub(super) fn visit_resolution_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let request = self
            .state
            .resolving
            .as_ref()
            .unwrap()
            .mana_payment
            .as_ref()
            .unwrap();
        if request.discard {
            let choice = self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .choice
                .as_ref()
                .unwrap();
            for (id, _) in self.state.objects.iter().enumerate() {
                if self.effect_choice_candidate(
                    choice,
                    request.payer,
                    self.object_ref(id as CardId),
                ) && emit(Action::Discard { card: id as CardId })
                {
                    return true;
                }
            }
        }
        if let Some(group) = &request.stack_payment {
            if !group.confirmed {
                let finish = if group.selected.is_empty() {
                    Action::DeclineResolutionMana
                } else {
                    Action::ConfirmStackPayments
                };
                if emit(finish) {
                    return true;
                }
                let Some(generic) = request.cost.generic.checked_add(group.generic_each) else {
                    return false;
                };
                let goal = FundingGoal {
                    actor: request.payer,
                    required: [0; 6],
                    generic,
                    reserve: None,
                    source: None,
                };
                // All choices at this step have the same aggregate cost. One
                // funding query suffices regardless of the number of spells.
                let mut candidates = self
                    .state
                    .stack
                    .iter()
                    .filter(|item| {
                        item.controller == request.payer && !group.selected.contains(&item.id)
                    })
                    .peekable();
                return candidates.peek().is_some()
                    && self.can_fund_for(goal, mana_lots::Purpose::Other)
                    && candidates.any(|item| emit(Action::SelectStackPayment { id: item.id }));
            }
        } else if emit(Action::DeclineResolutionMana) {
            return true;
        }
        if request.discard_only {
            return false;
        }
        if self.visit_resolution_cost_selections(request, emit) {
            return true;
        }
        let goal_for = |cost: ManaCost| FundingGoal {
            reserve: None,
            actor: request.payer,
            required: cost.colored,
            generic: cost.generic,
            source: None,
        };
        let costs = || {
            std::iter::once(request.remaining_mana()).chain(request.alternatives.iter().copied())
        };
        let can_pay_life = self.resolution_life_available(request.payer, request.life);
        if !can_pay_life && request.choices.is_none() {
            return false;
        }
        if request.route_selected() && can_pay_life && self.resolution_objects_ready(request) {
            for goal in costs().map(goal_for) {
                let state = FundingState::from_game(self, &goal);
                if state.visit_available_payments(&goal, |payment| {
                    emit(Action::PayResolutionMana {
                        payment: concrete_payment(payment),
                    })
                }) {
                    return true;
                }
            }
        }
        if let Some(waterbend) = &request.waterbend {
            let payment = waterbend::TapPayment::waterbend(u64::from(waterbend.amount));
            let player = request.payer;
            let pool = self
                .available_mana(player, mana_lots::Purpose::Other)
                .map(u128::from);
            let remaining = request.remaining_mana();
            let payable = |generic, masks: &[u64; 32]| {
                convoke::payable_in(
                    self,
                    player,
                    mana_lots::Purpose::Other,
                    pool,
                    self.mana_lots(player),
                    remaining.colored,
                    generic,
                    masks,
                )
            };
            if let Some(selected) = &waterbend.selected {
                if remaining.generic == 0 || selected.len() as u64 == payment.cap() {
                    return false;
                }
                let mut excluded = selected.clone();
                for id in 0..self.state.objects.len() {
                    let object = self.object_ref(id as CardId);
                    if selected.contains(&object) || !payment.eligible(self, player, object) {
                        continue;
                    }
                    excluded.push(object);
                    let mut masks = [0; 32];
                    payment.add_exclusive_masks(
                        self,
                        player,
                        &mut masks,
                        (false, false),
                        &excluded,
                        excluded.len(),
                    );
                    if payable(remaining.generic - 1, &masks)
                        && emit(Action::ChooseWaterbender { object })
                    {
                        return true;
                    }
                    excluded.pop();
                }
                return false;
            }
            let mut masks = [0; 32];
            payment.add_exclusive_masks(self, player, &mut masks, (false, false), &[], 0);
            if masks[0] != 0 && payable(remaining.generic, &masks) && emit(Action::BeginWaterbend) {
                return true;
            }
        }
        // An offered mana cost opens the same window before the final payment,
        // including while its nonmana selections are still incomplete.
        let goal = if let Some(choices) = &request.choices {
            choices
                .options
                .iter()
                .map(|choice| goal_for(choice.mana))
                .find(FundingGoal::requires_mana)
        } else {
            costs().map(goal_for).find(FundingGoal::requires_mana)
        };
        let Some(goal) = goal else {
            return false;
        };
        let mut state = FundingState::from_game(self, &goal);
        // An explicit resolution request opens its own window independently of
        // any suspended announcement's cost-payment phase.
        state.set_cost_context(None);
        state.set_tap_payment(
            request
                .waterbend
                .as_ref()
                .map(|payment| waterbend::TapPayment::waterbend(u64::from(payment.amount))),
        );
        state.visit_distinct_actions(
            &goal,
            |step| {
                if request.stack_payment.is_none() {
                    // The resolution payment can be declined, but the mana
                    // ability must be able to pay its own costs first.
                    return state.can_fund_mana_ability(step);
                }
                // Once the protected set is locked, spending mana is mandatory.
                state.visit_applied_for(step, Some(&goal), &mut |next| {
                    next.reachable(&goal, &mut HashSet::new())
                })
            },
            emit,
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// A mana ability in an enclosing guided payment window must leave some
    /// completion of that window. Reuse its exact resource search, retaining
    /// complete plans so later scalar choices cannot mix incompatible prefixes.
    pub(super) fn prepare_mana_allocations(&mut self, action: &Action) {
        let payment = match action {
            Action::ActivateMana { payment, .. }
            | Action::ActivateBorrowedMana { payment, .. }
            | Action::ActivateGraveyardBorrowedMana { payment, .. }
            | Action::ActivateInheritedMana { payment, .. }
            | Action::PayCosts { payment } => payment,
            _ => return,
        };
        let Some(actor) = self.semantic_actor() else {
            return;
        };
        if *payment == [0; 6]
            || self.mana_lots(actor).is_empty()
            || self
                .state
                .mana_lots
                .as_ref()
                .is_some_and(|state| state.replay.is_some())
        {
            return;
        }
        if matches!(action, Action::PayCosts { .. }) {
            let snow_domain = self
                .mana_payment_domain()
                .filter(|domain| domain.snow.is_some() || domain.snow_as_any_color.is_some());
            if let Some(domain) = snow_domain
                && !payment_symbols::restricted(self.mana_lots(actor))
                && let Some(a) = self
                    .state
                    .announcing
                    .as_ref()
                    .filter(|a| a.production.is_none())
            {
                let lots = self.mana_lots(actor);
                let mut viable = Vec::new();
                mana_lots::visit_allocations(
                    self,
                    self.state.players[actor.index()].mana.map(u128::from),
                    lots,
                    self.purpose_for_item(&a.item),
                    payment.map(u64::from),
                    |plan| {
                        if snow_allocation_valid(domain, *payment, lots, &plan) {
                            viable.push(
                                plan.into_iter()
                                    .map(|row| {
                                        row.map(|amount| {
                                            u32::try_from(amount)
                                                .expect("concrete snow mana payment")
                                        })
                                    })
                                    .collect(),
                            );
                        }
                    },
                );
                assert!(!viable.is_empty(), "validated snow mana allocation");
                self.state.mana_lots.as_mut().unwrap().prepared = Some(viable);
                return;
            }
            let Some(a) = self
                .state
                .announcing
                .as_ref()
                .filter(|a| a.production.is_some())
            else {
                return;
            };
            let frames = self
                .state
                .mana_announcement_stack
                .as_deref()
                .map_or(&[][..], |frames| frames.as_slice());
            let terminal = a
                .mana_output
                .as_ref()
                .and_then(|o| o.resume.as_deref())
                .is_some_and(|pending| self.guided_mana_goal(pending).is_some());
            if frames.is_empty() && !terminal {
                return;
            }
            let goal = self.funding_goal(a);
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(self.purpose_for_item(&a.item));
            world.set_payment_context(a);
            let quality = self
                .state
                .mana_lots
                .as_ref()
                .and_then(|m| m.announcement_quality.as_ref())
                .map(|(_, q)| q);
            world.set_funding_continuation(a, frames, quality);
            let mut viable = Vec::new();
            world.visit_funding_continuation_allocations(&goal, Some(*payment), &mut |plan| {
                if snow_domain.is_some_and(|domain| {
                    !snow_allocation_valid(domain, *payment, self.mana_lots(actor), plan)
                }) {
                    return false;
                }
                let allocation = plan
                    .iter()
                    .map(|row| row.map(|n| u32::try_from(n).expect("concrete action payment")))
                    .collect::<Vec<_>>();
                if !viable.contains(&allocation) {
                    viable.push(allocation);
                }
                false
            });
            assert!(
                !viable.is_empty(),
                "validated mana payment has a completion"
            );
            self.state.mana_lots.as_mut().unwrap().prepared = Some(viable);
            return;
        }
        let (goal, convoke, evidence, tap_payment) = match self.state.pending {
            Pending::PayCosts { .. }
            | Pending::Convoke { .. }
            | Pending::Improvise { .. }
            | Pending::Delve { .. }
            | Pending::Waterbend { .. }
            | Pending::CreatureTapPayment { .. } => {
                let a = self.state.announcing.as_ref().unwrap();
                (
                    self.funding_goal(a),
                    a.item.kind == StackKind::Spell && convoke::item_potential(self, &a.item),
                    a.evidence.as_ref().map(|e| e.threshold),
                    a.tap_payment(),
                )
            }
            Pending::AttackPayment { .. } | Pending::BlockPayment { .. } => {
                let request = self.state.combat_payment.as_ref().unwrap();
                (
                    FundingGoal {
                        actor,
                        required: [0; 6],
                        generic: request.generic,
                        reserve: None,
                        source: None,
                    },
                    false,
                    None,
                    None,
                )
            }
            Pending::CompanionPayment { .. } => (companions::goal(actor), false, None, None),
            Pending::PlotPayment { .. } => (self.plot_payment().unwrap().goal(), false, None, None),
            Pending::RoomUnlockPayment { .. } => (
                self.state
                    .room_unlock_payment()
                    .expect("Room unlock payment")
                    .goal(),
                false,
                None,
                None,
            ),
            Pending::FaceUpPayment { .. } => {
                let request = self.face_up_payment().unwrap();
                (
                    FundingGoal {
                        actor,
                        required: request.cost.colored,
                        generic: request.cost.generic,
                        reserve: None,
                        source: None,
                    },
                    false,
                    None,
                    None,
                )
            }
            _ => return,
        };
        let mut world = FundingState::from_game_with_convoke(self, &goal, convoke);
        world.set_tap_payment(tap_payment);
        let mut viable = Vec::new();
        for step in world.action_moves(&goal) {
            if world.action(&step) != *action {
                continue;
            }
            if world.visit_applied_for(&step, Some(&goal), &mut |next| {
                next.reachable_with_evidence(&goal, evidence, &mut HashSet::new())
            }) {
                let allocation = step
                    .allocation
                    .iter()
                    .map(|row| row.map(|n| u32::try_from(n).expect("concrete action payment")))
                    .collect::<Vec<_>>();
                if !viable.contains(&allocation) {
                    viable.push(allocation)
                }
            }
        }
        assert!(
            !viable.is_empty(),
            "validated guided mana action has a completion"
        );
        self.state.mana_lots.as_mut().unwrap().prepared = Some(viable);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
type CounterCostFundingKey = (FundingKey, Vec<(ObjectRef, CounterKind, u64, bool)>);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    /// Each exact bearer and kind is part of one distributed removal event.
    /// Aggregate its selected units without enumerating pairs of prefix actions.
    fn selected_counter_counts(
        selected: &[(ObjectRef, CounterKind)],
    ) -> std::collections::BTreeMap<(ObjectRef, CounterKind), u64> {
        let mut counts = std::collections::BTreeMap::new();
        for &choice in selected {
            *counts.entry(choice).or_default() += 1;
        }
        counts
    }

    fn project_counter_cost_removal(&mut self, index: usize, kind: CounterKind, amount: u64) {
        let r = self.reference(self.resources[index].id);
        let mut counters = self.counter_amounts(r.card).to_owned();
        counters.remove(kind, amount);
        let object = &mut self.resources[index].object;
        if kind.is_named() {
            self.zone_change_turn_history.removed_named_counters[object.controller.index()] |=
                kind.history_bit();
        }
        object.counters = counters.hot();
        self.expire_projected_basic_land_types(r, &counters);
        live_counters::set(&mut self.named_counters, r, counters.into_named());
        if kind == CounterKind::Blight {
            self.expire_projected_blighted_land(r);
        }
    }
    fn counter_payment_possible(
        &self,
        goal: &FundingGoal,
        requirement: CounterCostRequirement,
        selected: &[(ObjectRef, CounterKind)],
    ) -> bool {
        let CounterCostRequirement {
            amount,
            kind: required_kind,
            ..
        } = requirement;
        if selected.len() > amount as usize {
            return false;
        }
        let mut after = self.clone();
        for ((object, kind), quantity) in Self::selected_counter_counts(selected) {
            let Some(index) = self.resources.iter().position(|r| r.id == object.card) else {
                return false;
            };
            if required_kind.is_some_and(|required| required != kind)
                || !additional_costs::counter_cost_bearer(self, self.actor, object, requirement)
                || self.counter_amounts(object.card).get(kind) < quantity
            {
                return false;
            }
            after.project_counter_cost_removal(index, kind, quantity);
        }
        if !after.obligations(goal) || !after.reserved_costs_payable(goal) {
            return false;
        }
        let reserved =
            goal.source
                .as_ref()
                .map_or(0u128, |(source, index, selected, definition, ..)| {
                    if !additional_costs::counter_cost_bearer(
                        &after,
                        after.actor,
                        *source,
                        requirement,
                    ) {
                        return 0;
                    }
                    let loyalty = definition
                        .activation(*index)
                        .cost
                        .loyalty
                        .filter(|change| *change < 0)
                        .map_or(0, |change| u64::from(change.unsigned_abs()));
                    required_kind.map_or_else(
                        || selected.total() + u128::from(loyalty),
                        |kind| {
                            u128::from(selected.get(kind))
                                + if kind == CounterKind::Loyalty {
                                    u128::from(loyalty)
                                } else {
                                    0
                                }
                        },
                    )
                });
        let available = after
            .resources
            .iter()
            .filter(|r| {
                additional_costs::counter_cost_bearer(
                    &after,
                    self.actor,
                    after.reference(r.id),
                    requirement,
                )
            })
            .map(|r| {
                let counts = ability_world::CharacteristicWorld::counter_amounts(&after, r.id);
                required_kind.map_or_else(|| counts.total(), |kind| u128::from(counts.get(kind)))
            })
            .sum::<u128>();
        available.saturating_sub(reserved) >= u128::from(amount) - selected.len() as u128
    }
    /// A mana window consisting only of taps and mana production cannot
    /// increase the number of counters on permanents the payer controls.
    fn fixed_counter_cost_deficit(
        &self,
        requirement: CounterCostRequirement,
        selected: &[(ObjectRef, CounterKind)],
    ) -> bool {
        let CounterCostRequirement { amount, kind, .. } = requirement;
        let state = &self.game.state;
        let upper = state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == self.actor
                    && requirement.excluded_source != Some(self.reference(id as CardId))
            })
            .map(|(id, _)| {
                // Include other types in case tapping changes a type layer.
                let counters = self.counter_amounts(id as CardId);
                kind.map_or_else(|| counters.total(), |kind| u128::from(counters.get(kind)))
            })
            .sum::<u128>();
        // A tap-only window cannot replenish an overdrawn exact bearer.
        let invalid_selection = Self::selected_counter_counts(selected).into_iter().any(
            |((reference, kind), quantity)| {
                let object = self.object(reference.card);
                self.reference(reference.card) != reference
                    || requirement.excluded_source == Some(reference)
                    || object.zone != Zone::Battlefield
                    || object.controller != self.actor
                    || quantity > self.counter_amounts(reference.card).get(kind)
            },
        );
        (upper < u128::from(amount) || invalid_selection)
            && self.fixed_payment_inventory(Self::only_tap_mana)
    }

    /// Check dormant abilities as well as live ones. Each caller specifies
    /// which taps preserve its resource bound. A life surcharge can still
    /// exile library cards, but that does not add counters or graveyard cards.
    fn fixed_payment_inventory(&self, preserves: fn(&ActivatedAbility) -> bool) -> bool {
        self.entry_projection.is_none()
            && self.controls().is_none()
            && self
                .roles()
                .is_none_or(|roles| roles.source_linked_effects.is_empty())
            && self.fixed_payment_routes(preserves)
    }

    fn fixed_payment_routes(&self, preserves: fn(&ActivatedAbility) -> bool) -> bool {
        let state = &self.game.state;
        if self.continuation.is_some()
            || state.temporary_controls.is_some()
            // A live linked source cannot leave through any route audited below.
            || state.exile_links.iter().any(|link| {
                self.reference(link.source.card) != link.source
                    || self.object(link.source.card).zone != Zone::Battlefield
            })
            || state.borrowed_links.is_some()
            || state.borrowed_slots.is_some()
            || state.graveyard_borrowing.is_some()
            || self.inheritance_possible
            || state.activation_observers.is_some()
            || state.temporary_abilities.is_some()
            || state.self_granted_abilities.is_some()
            || !self.fixed_copy_recipes()
        {
            return false;
        }
        for object in &state.objects {
            let card = object.card;
            // Include dormant definitions that could become available after
            // another source taps. Sacrifice grants and borrowed slots can
            // introduce effects outside the tap-only proof.
            if object.zone == Zone::Command
                || object.zone == Zone::Battlefield
                    && (card.borrows_activations()
                        || card.controls_attached()
                        || card.static_ability_groups().iter().any(|group| {
                            group.fragments.iter().any(|fragment| {
                                matches!(
                                    fragment,
                                    StaticAbilityFragment::AttachmentSacrificeMana(_)
                                        | StaticAbilityFragment::AttachmentManaActivation(_)
                                )
                            })
                        }))
            {
                return false;
            }
            let payer_controls = match object.zone {
                Zone::Battlefield => object.controller == self.actor,
                Zone::Hand | Zone::Graveyard => object.owner == self.actor,
                _ => false,
            };
            if payer_controls
                && card
                    .activations()
                    .iter()
                    .enumerate()
                    .any(|(index, ability)| {
                        ability.source_zone() == object.zone
                            && ability.mana_production().is_some()
                            && (!preserves(ability)
                                || card.activation_put_counter(index as u16).is_some())
                    })
            {
                return false;
            }
        }
        true
    }
    fn fund_counter_cost(
        &self,
        goal: &FundingGoal,
        requirement: CounterCostRequirement,
        selected: &[(ObjectRef, CounterKind)],
        visited: &mut HashSet<CounterCostFundingKey>,
    ) -> bool {
        if !self.obligations(goal) {
            return false;
        }
        // Mana abilities are activated before paying this nonmana cost. The
        // chosen counters remain reserved, rather than being removed before
        // counter-dependent mana production has been evaluated.
        let purpose = self.payment_purpose(goal);
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        if mana_requirements_payable(
            self,
            goal.actor,
            purpose,
            mana_lots::available(self.mana, &self.lots, purpose),
            &self.lots,
            adjusted,
            (goal.required, goal.snow_cost()),
        ) && goal.activation_life_payable(self)
            && self.counter_payment_possible(goal, requirement, selected)
        {
            return true;
        }
        if !self.optimistic(goal) {
            return false;
        }
        let facts = selected
            .iter()
            .map(|&(r, kind)| {
                (
                    r,
                    kind,
                    ability_world::CharacteristicWorld::counter_count(self, r.card, kind),
                    additional_costs::counter_cost_bearer(self, self.actor, r, requirement),
                )
            })
            .collect();
        if !visited.insert((self.key(goal), facts)) {
            return false;
        }
        for deferred in [false, true] {
            let moves = if deferred {
                self.deferred_moves(goal)
            } else {
                self.moves(goal)
            };
            for step in moves {
                if self.visit_applied_for(&step, Some(goal), &mut |next| {
                    next.fund_counter_cost(goal, requirement, selected, visited)
                }) {
                    return true;
                }
            }
        }
        false
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn current_counter_cost_payable(&self, announcement: &Announcement) -> bool {
        let goal = self.funding_goal(announcement);
        let requirement = announcement
            .counter_cost_spec()
            .and_then(|cost| {
                cost.kind
                    .counter_requirement(announcement.item.source.map(|source| source.object))
            })
            .expect("distributed counter cost");
        let selected = announcement.creature_counter_cost.as_deref();
        // A selectable prefix can depend on future mana abilities. Only
        // keep selecting now if the complete payment fits the live inventory.
        FundingState::from_game(self, &goal).counter_payment_possible(
            &goal,
            requirement,
            selected.map_or(&[], Vec::as_slice),
        )
    }

    pub(super) fn optional_counter_cost_mana(&self, announcement: &Announcement) -> bool {
        if announcement.cast_costs.is_some()
            || !matches!(announcement.item.kind, StackKind::ActivatedAbility { .. })
        {
            return false;
        }
        let goal = self.funding_goal(announcement);
        goal.requires_mana()
            && !FundingState::from_game(self, &goal)
                .fixed_payment_inventory(FundingState::only_tap_mana)
    }

    pub(super) fn counter_cost_fundable(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        spec: AdditionalCost,
        selected: &[(ObjectRef, CounterKind)],
    ) -> bool {
        let source = goal.source.as_ref().map(|(source, ..)| *source);
        let requirement = spec.kind.counter_requirement(source).unwrap();
        if selected
            .iter()
            .any(|&(_, kind)| requirement.kind.is_some_and(|required| kind != required))
        {
            return false;
        }
        if self
            .state
            .announcing
            .as_ref()
            .is_some_and(|a| a.cast_costs.as_ref().is_some_and(|c| c.mana_closed))
        {
            return self.cast_cost_counters_fundable(selected);
        }
        if self
            .state
            .announcing
            .as_ref()
            .is_some_and(|a| a.cast_costs.is_some())
        {
            if let Some(result) = self.preview_optional_cast_costs(
                goal.clone(),
                purpose,
                ObjectRef {
                    card: CardId::MAX,
                    generation: 0,
                },
                Some(spec),
                None,
                &[],
                false,
                selected,
                &[],
            ) {
                return result;
            }
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(purpose);
            world.set_cost_counter_prefix(selected);
            return world.reachable(&goal, &mut HashSet::new());
        }
        let mut world = FundingState::with_counter_bearers(
            self,
            &goal,
            true,
            matches!(
                spec.kind,
                EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            ),
        );
        world.convoke = false;
        world.set_purpose(purpose);
        if world.fixed_counter_cost_deficit(requirement, selected) {
            return false;
        }
        world.fund_counter_cost(&goal, requirement, selected, &mut HashSet::new())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn combat_tax_fundable(&self, player: Player, generic: u32) -> bool {
        let goal = FundingGoal {
            reserve: None,
            actor: player,
            required: [0; 6],
            generic,
            source: None,
        };
        let state = FundingState::from_game(self, &goal);
        Self::combat_funding_reachable(&state, &goal)
    }
    fn combat_funding_reachable(state: &FundingState<'_>, goal: &FundingGoal) -> bool {
        if state.game.state.attack_enlist.is_none() {
            return state.reachable(goal, &mut HashSet::new());
        }
        state.reachable_with_completion(goal, None, &mut HashSet::new(), &mut |world| {
            world.game.enlist_payable_in(world, goal.actor)
                && world.complete_funding_continuation(goal)
        })
    }
    pub(super) fn visit_combat_tax_payment(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let payment = self.state.combat_payment.as_ref().unwrap();
        let goal = FundingGoal {
            reserve: None,
            actor: payment.player,
            required: [0; 6],
            generic: payment.generic,
            source: None,
        };
        let state = FundingState::from_game(self, &goal);
        if self.enlist_payable_in(self, payment.player)
            && state.visit_available_payments(&goal, |mana| {
                emit(payment.payment_action(concrete_payment(mana)))
            })
        {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            |step| {
                state.visit_applied_for(step, Some(&goal), &mut |next| {
                    Self::combat_funding_reachable(next, &goal)
                })
            },
            emit,
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn self_graveyard_announcement_fundable(
        &self,
        a: &Announcement,
        cost: ManaCost,
    ) -> bool {
        let source = a.item.source.expect("graveyard route spell source");
        let base = Self::with_kicker_cost(
            Self::with_offspring_cost(
                cost,
                source.card,
                a.item.cast.is_some_and(|c| c.offspring == Some(true)),
            ),
            source.card,
            a.item.cast.as_ref(),
        );
        let Some(total) = self.spell_total_for_definition(
            a.item.controller,
            source.id,
            a.apply_defiler_reductions(base),
            source.card,
        ) else {
            return false;
        };
        let mut proposed = a.clone();
        proposed.cost = Some(cost);
        proposed.total_cost = Some(total);
        proposed.initialize_cast_costs(convoke::item_cost_potential(self, &proposed.item));
        let goal = self.funding_goal(&proposed);
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &proposed.item),
        );
        world.set_purpose(self.purpose_for_item(&proposed.item));
        world.set_payment_context(&proposed);
        world.reachable(&goal, &mut HashSet::new())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    /// This paid child will commit before its parent resumes. Carry only that
    /// activation's use receipt into the virtual completion world; its costs
    /// and output domain have already been evaluated in the post-cost world.
    fn project_paid_mana_use(&mut self, item: &SpellView) {
        if item.is_copy {
            return;
        }
        self.artifact_activated[item.controller.index()] |= item.began_artifact_activation();
        let Some(key) = item.mana_activation_key() else {
            return;
        };
        let rules = key.definition.activation(key.ability);
        if rules.exhaust {
            // The activation event survives departure of its exact source.
            self.exhaust_activated[item.controller.index()] = true;
        }
        let Some(index) = self.resources.iter().position(|r| {
            r.id == key.source.card
                && r.object.generation == key.source.generation
                && r.object.zone == rules.source_zone()
        }) else {
            return;
        };
        if let Some(timestamp) = key.self_grant {
            if rules.has_use_limit() {
                self.self_grant_uses.push((key.source, timestamp));
            }
        } else if let Some(slot) = key.borrowed_slot {
            self.borrowed_uses.push((key.source, slot));
        } else if !item.is_retained_copy_activation()
            && !(key.grant.is_some() && key.definition.granted_mana_template(Some(key.ability)))
            && self.definition(key.source.card) == key.definition
            && self.ability_origin(key.source.card) == key.source_origin
        {
            self.resources[index].object.used_abilities |=
                1u64.checked_shl(u32::from(key.ability)).unwrap_or(0);
        }
    }

    /// Costs and entry choices already belong to this world. Add only the
    /// actual post-cost receipt output and completed use; never replay payment.
    pub(super) fn visit_paid_mana_output(
        &self,
        a: &Announcement,
        selected: Option<Mana>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let bonus = a.item.tap_mana_bonus(self);
        let quality = a.mana_output.as_ref().map_or_else(
            || {
                self.game
                    .state
                    .mana_lots
                    .as_ref()
                    .and_then(|m| m.announcement_quality)
                    .map(|(_, q)| q)
            },
            |o| o.quality,
        );
        let mut finish = |production| {
            if selected.is_some_and(|chosen| chosen != production) {
                return false;
            }
            let Some(replaced) = bonus.replace_production(production) else {
                return false;
            };
            bonus.visit(production, |bonus| {
                if !self.completed_mana_fits(replaced, bonus.total) {
                    return false;
                }
                let mut next = self.clone();
                next.add_completed_mana(replaced, quality);
                next.add_funding_tap_bonus(bonus);
                if let Some(output) = &a.mana_output {
                    next.project_mana_color_change(output, production);
                }
                next.project_paid_mana_use(&a.item);
                let followup = match (a.item.kind, a.item.source) {
                    (StackKind::ActivatedAbility { ability }, Some(source)) => source
                        .card
                        .activation(ability)
                        .mana_followup()
                        .map(|followup| {
                            let lki = matches!(followup, ManaFollowup::DamageController(_))
                                .then_some(DamageSource {
                                    reference: source.object,
                                    object: source.id,
                                    controller: source.facts.controller,
                                    facts: source.facts,
                                    keywords: a.item.source_keywords,
                                });
                            (source.object, followup, lki)
                        }),
                    _ => None,
                };
                next.visit_mana_followup(followup, emit)
            })
        };
        if let Some(output) = &a.mana_output {
            let amount = output.fallback_amount(&a.item);
            if let Some(split) = output.unselected_split(self, amount) {
                if let Some(production) = selected {
                    return split.contains(production) && finish(production);
                }
                return self.visit_projected_mana_split(
                    split,
                    self.game.mana_output_parent_goal().as_ref(),
                    quality,
                    &bonus,
                    finish,
                );
            }
            output.visit(self, amount, finish)
        } else if let Some(production) = a.production {
            finish(production)
        } else {
            emit(self)
        }
    }
    pub(super) fn paid_mana_parent_fundable(&self, a: &Announcement) -> bool {
        if let Some(parent) = self
            .game
            .state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.last())
        {
            let goal = self.game.funding_goal(&parent.announcement);
            self.reachable_with_evidence(
                &goal,
                parent.announcement.evidence.as_ref().map(|e| e.threshold),
                &mut HashSet::new(),
            )
        } else {
            a.mana_output
                .as_ref()
                .and_then(|o| o.resume.as_deref())
                .is_none_or(|pending| self.guided_mana_resume_fundable(pending))
        }
    }
    pub(super) fn guided_mana_resume_fundable(&self, pending: &Pending) -> bool {
        let Some(goal) = self.game.guided_mana_goal(pending) else {
            return true;
        };
        let mut next = self.clone();
        next.set_purpose(self.game.guided_payment_mana_purpose(pending));
        next.set_cost_context(None);
        next.payment_source = None;
        next.cost_group = None;
        next.convoke = false;
        next.activation_tap_payment = None;
        next.continuation = None;
        next.continuation_memo = None;
        // Reaching a non-announcement resume completed every mana frame. Only
        // the now-finished chain is retired; a repeatable converter may run anew.
        next.active_mana_keys = Some(Vec::new());
        if let Pending::FaceUpPayment { .. } = pending {
            next.required_face_up = self.game.face_up_payment().map(|r| r.object);
        }
        next.reachable_with_completion(&goal, None, &mut HashSet::new(), &mut |world| {
            let valid = match pending {
                Pending::PlotPayment { .. } => world
                    .game
                    .plot_payment()
                    .is_some_and(|request| request.source_is_current(world)),
                Pending::RoomUnlockPayment { .. } => world
                    .game
                    .state
                    .room_unlock_payment()
                    .is_some_and(|request| request.source_is_current(world)),
                _ => true,
            };
            valid && world.cost_completion()
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn guided_mana_goal(&self, pending: &Pending) -> Option<FundingGoal> {
        let (actor, required, generic) = match pending {
            Pending::ResolutionMana { player } => {
                let request = self.state.resolving.as_ref()?.mana_payment.as_ref()?;
                if request.payer != *player || !request.stack_payment.as_ref()?.confirmed {
                    return None;
                }
                let cost = request.remaining_mana();
                (request.payer, cost.colored, cost.generic)
            }
            Pending::CompanionPayment { player } => return Some(companions::goal(*player)),
            Pending::PlotPayment { .. } => return Some(self.plot_payment()?.goal()),
            Pending::RoomUnlockPayment { .. } => {
                return Some(self.state.room_unlock_payment()?.goal());
            }
            Pending::FaceUpPayment { .. } => {
                let r = self.face_up_payment()?;
                (r.controller, r.cost.colored, r.cost.generic)
            }
            Pending::AttackPayment { .. } | Pending::BlockPayment { .. } => {
                let r = self.state.combat_payment.as_ref()?;
                (r.player, [0; 6], r.generic)
            }
            _ => return None,
        };
        Some(FundingGoal {
            actor,
            required,
            generic,
            reserve: None,
            source: None,
        })
    }
    pub(super) fn paid_mana_parent_world<'g>(&'g self, a: &'g Announcement) -> FundingState<'g> {
        if let Some((parent, outer)) = self
            .state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.split_last())
        {
            let goal = self.funding_goal(&parent.announcement);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                parent.announcement.item.kind == StackKind::Spell
                    && convoke::item_potential(self, &parent.announcement.item),
            );
            world.set_purpose(self.purpose_for_item(&parent.announcement.item));
            world.set_payment_context(&parent.announcement);
            world.set_funding_continuation(
                &parent.announcement,
                outer,
                parent.quality.as_ref().map(|(_, q)| q),
            );
            world
        } else {
            let resume = a.mana_output.as_ref().and_then(|o| o.resume.as_deref());
            let goal = resume
                .and_then(|pending| self.guided_mana_goal(pending))
                .unwrap_or(FundingGoal {
                    actor: a.item.controller,
                    required: [0; 6],
                    generic: 0,
                    reserve: None,
                    source: None,
                });
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(resume.map_or(mana_lots::Purpose::Other, |pending| {
                self.guided_payment_mana_purpose(pending)
            }));
            world.set_cost_context(None);
            world.payment_source = None;
            world.cost_group = None;
            world.convoke = false;
            world.activation_tap_payment = None;
            world.continuation = None;
            world.continuation_memo = None;
            world.active_mana_keys = Some(Vec::new());
            world
        }
    }
    pub(super) fn mana_output_parent_goal(&self) -> Option<FundingGoal> {
        let a = self.state.announcing.as_ref()?;
        let output = a.mana_output.as_ref()?;
        self.state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.last())
            .map(|frame| self.funding_goal(&frame.announcement))
            .or_else(|| {
                output
                    .resume
                    .as_deref()
                    .and_then(|pending| self.guided_mana_goal(pending))
            })
    }

    pub(super) fn mana_split_output_may_fund(&self, upper: Mana) -> bool {
        let Some(goal) = self.mana_output_parent_goal() else {
            return true;
        };
        let a = self.state.announcing.as_ref().expect("paid split mana");
        let output = a.mana_output.as_ref().expect("paid split output");
        let mut world = self.paid_mana_parent_world(a);
        let receipt = a.item.tap_mana_bonus(&world);
        if receipt.has_trigger_bonuses() {
            return true;
        }
        let Some(replaced) = receipt.replace_production(upper) else {
            return true;
        };
        world.add_completed_mana(replaced, output.quality);
        world.project_paid_mana_use(&a.item);
        world.optimistic(&goal)
    }

    pub(super) fn mana_output_choice_fundable(&self, production: Mana) -> bool {
        let a = self
            .state
            .announcing
            .as_ref()
            .expect("owned mana announcement");
        // Free and optional resumes have no parent completion to constrain.
        if self.state.mana_announcement_stack.is_none()
            && a.mana_output
                .as_ref()
                .and_then(|o| o.resume.as_deref())
                .is_none_or(|pending| self.guided_mana_goal(pending).is_none())
        {
            return true;
        }
        self.paid_mana_parent_world(a)
            .visit_paid_mana_output(a, Some(production), &mut |next| {
                next.paid_mana_parent_fundable(a)
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn tap_bonus_choice_fundable(&self, bonus: Mana) -> bool {
        let choice = self
            .state
            .mana_lots
            .as_ref()
            .unwrap()
            .tap_bonus
            .as_ref()
            .unwrap();
        if let Some(a) = &self.state.announcing {
            let goal = self.funding_goal(a);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                a.item.kind == StackKind::Spell && convoke::item_potential(self, &a.item),
            );
            world.set_purpose(self.purpose_for_item(&a.item));
            world.set_payment_context(a);
            world.set_funding_continuation(
                a,
                self.state
                    .mana_announcement_stack
                    .as_deref()
                    .map_or(&[], Vec::as_slice),
                self.state
                    .mana_lots
                    .as_ref()
                    .and_then(|m| m.announcement_quality.as_ref().map(|(_, q)| q)),
            );
            choice.visit_output(bonus, |output| {
                if !world.completed_mana_fits([0; 6], output.total) {
                    return false;
                }
                let mut completed = world.clone();
                completed.add_funding_tap_bonus(output);
                completed.reachable_with_evidence(
                    &goal,
                    a.evidence.as_ref().map(|e| e.threshold),
                    &mut HashSet::new(),
                )
            })
        } else if let Some(goal) = choice
            .previous
            .as_ref()
            .and_then(|pending| self.guided_mana_goal(pending))
        {
            let world = FundingState::from_game(self, &goal);
            choice.visit_output(bonus, |output| {
                if !world.completed_mana_fits([0; 6], output.total) {
                    return false;
                }
                let mut completed = world.clone();
                completed.add_funding_tap_bonus(output);
                completed.reachable_with_evidence(&goal, None, &mut HashSet::new())
            })
        } else {
            choice.visit_output(bonus, |output| {
                self.state.players[choice.player.index()]
                    .mana
                    .into_iter()
                    .zip(output.total)
                    .all(|(pool, addition)| pool.checked_add(addition).is_some())
            })
        }
    }
}
