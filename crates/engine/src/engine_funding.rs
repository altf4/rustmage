//! Single-witness payment checks. Complex mana is generated before declaration.
use super::*;
use crate::cards::{ManaFollowup, ReplacementFilter, StaticAbilityFragment};
use ability_world::CharacteristicWorld;
use std::cell::OnceCell;
use std::rc::Rc;
#[doc(hidden)]
#[path = "engine_funding_planner.rs"]
pub mod planner;
#[path = "engine_funding_sacrifice.rs"]
mod selected_sacrifice;
#[path = "engine_funding_sources.rs"]
mod sources;
#[path = "engine_funding_tap_trace.rs"]
mod tap_trace;
#[cfg(feature = "test-support")]
thread_local! {
    /// Whole-world source checks across all inventory builds on this thread.
    pub static TEST_SOURCE_PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Arena rows visited to make initial projections for Crew.
    pub static TEST_CREW_FUNDING_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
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
use funding_entries::EntryProjection;
#[doc(hidden)]
#[path = "engine_funding_linked_copies.rs"]
pub mod funding_linked_copies;

/// Activation discounts may depend on whether an artifact activation has
/// already begun. Keep its projected turn history distinct on the same board.
#[derive(Default)]
pub(super) struct PrioritySources {
    by_artifact_history: [OnceCell<Vec<FundingMove>>; 2],
    wide_activations: OnceCell<Vec<FundingMove>>,
    no_mana_producers: OnceCell<bool>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct ManaMoves {
    steps: Vec<FundingMove>,
    goal_specific: bool,
}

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
                if route.waives_printed_mana() {
                    0
                } else {
                    definition.activation_snow_cost(*index)
                }
            })
    }

    fn tap_before_single_counter_cost(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|(_, index, _, definition, ..)| {
                activations::tap_before_single_counter_cost(definition.activation(*index))
            })
    }

    fn source_tap_committed(&self, game: &Game) -> bool {
        game.state.announcing.as_ref().is_some_and(|announcement| {
            announcement.additional_paid
                && self.source.as_ref().is_some_and(|(object, ability, ..)| {
                    announcement.item.kind == (StackKind::ActivatedAbility { ability: *ability })
                        && announcement
                            .item
                            .source
                            .is_some_and(|source| source.object == *object)
                })
                && self.tap_before_single_counter_cost()
        })
    }

    /// CR601.2g opens a window for the locked total, not the printed cost.
    /// Paying {0} still needs acknowledgment, but requires no mana.
    fn requires_mana(&self) -> bool {
        self.generic != 0 || self.required.iter().any(|&amount| amount != 0)
    }

    // A printed {0} still has a mana component. Callers proposing an
    // activation also check increases that have yet to enter the total.
    fn nonmana_activation(&self) -> bool {
        !self.requires_mana()
            && self
                .source
                .as_ref()
                .is_some_and(|(_, index, _, definition, ..)| {
                    !definition.activation(*index).cost.mana_component
                })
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
                let ability = definition.activation(*index);
                let increase = world.game().mana_activation_life_increase_for_goal(self);
                // Reserve the printed and Phyrexian life costs together.
                // Check them again after the actual mana choices.
                if route.extra_life() != 0
                    && world.life(self.actor)
                        < i128::from(ability.cost.life)
                            + i128::from(route.extra_life())
                            + i128::from(increase)
                {
                    return false;
                }
                life_loss::activation_payment_allowed(world, ability, *route, increase)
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

    fn reserved_object_payable<W: CharacteristicWorld + ?Sized>(&self, world: &W) -> bool {
        self.reserve.is_none_or(|(reference, spec)| {
            let kind = spec.in_zone(world.object(reference.card).zone).kind;
            (!kind.sacrifices_permanent_as_cost()
                || !world.sacrifice_payment_prohibited(reference.card))
                && (!additional_costs::exiles_from_graveyard(kind)
                    || !world.graveyard_exile_prohibited(reference.card))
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
fn requires_source(ability: &ActivatedAbility) -> bool {
    ability.exerts()
        || ability.reveals_hand_source_as_cost()
        || ability.cost.tap
        || ability.cost.sacrifice
        || ability.cost.discard
        || ability.cost.exile_self
        || ability.puts_source_on_library_bottom()
        || ability.cost.remove.is_some()
        || ability.source_counter_cost().is_some()
        || ability.all_source_counter_cost().is_some()
        || ability.cost.loyalty.is_some()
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
    citys_blessing: [bool; 2],
    /// Updated only by battlefield zone and control changes in this projection.
    controlled_permanents: [usize; 2],
    exhaust_activated: [bool; 2],
    artifact_activated: [bool; 2],
    permanent_left_battlefield: [bool; 2],
    void_active_this_turn: bool,
    day_night: Option<crate::cards::DayNight>,
    active: Player,
    mana: [u128; 6],
    lots: legality_work::Rows<mana_lots::Lot>,
    purpose: mana_lots::Purpose,
    payment_source: Option<ObjectRef>,
    payment_mana_life_increase: u64,
    exhaust_source_reuse_authorized: bool,
    source_use_independent: bool,
    required_face_up: Option<ObjectRef>,
    required_plot_payment: Option<&'g PlotPaymentView>,
    pub(super) contributors: Option<Box<crew::ContributorSelection>>,
    // Sparse last-known facts for exact enclosing sources that leave a speculative world.
    payment_departures: legality_work::Rows<PaymentDeparture>,
    watched_sources: legality_work::Rows<ObjectRef>,
    life: i128,
    other_life: i128,
    life_replacement_possible: bool,
    inheritance_possible: bool,
    hidden_library_tops: u8,
    resources: legality_work::Rows<Resource>,
    // Direct lookup for each characteristic query. Appended resources use
    // the same index, so a scan of N sources never needs N prefix searches.
    resource_by_id: legality_work::Rows<usize>,
    unblocked: legality_work::Rows<bool>,
    named_counters: live_counters::Rows,
    copy_recipes: copies::Rows,
    counter_placement_history: counter_placement_history::Rows,
    convoke: bool,
    activation_tap_payment: Option<waterbend::TapPayment>,
    creatures_died: u64,
    nontoken_creatures_died: u64,
    non_zombie_creature_died: bool,
    controlled_creatures_died: [u64; 2],
    graveyard_left: [u64; 2],
    food_sacrificed: [bool; 2],
    permanents_sacrificed: [u64; 2],
    pub(super) zone_change_turn_history: turn_facts::ZoneChangeTurnHistory,
    plus_one_counter_recipients: [bool; 2],
    sacrifice_group: legality_work::Rows<ObjectRef>,
    cost_group: Option<(AdditionalCost, legality_work::Rows<ObjectRef>)>,
    cast_costs: Option<Box<CostContext>>,
    entry_projection: Option<Box<EntryProjection>>,
    /// A projected completion removes only its resolved child from CR605.3c's
    /// active-instance chain; the real game's immutable active frames stay intact.
    active_mana_keys: Option<legality_work::Rows<mana_announcements::ManaActivationKey>>,
    borrowed_uses: legality_work::Rows<(ObjectRef, u64)>,
    self_grant_uses: legality_work::Rows<(ObjectRef, u64)>,
    graveyard_borrowing: graveyard_borrowing::Rows,
    borrowed_slots: borrowed_activations::SlotRows,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ability_world::CharacteristicWorld for FundingState<'_> {
    fn layer_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        Some(ability_evaluation::LayerOwner::Funding(
            std::ptr::from_ref(self).cast(),
        ))
    }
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
    fn has_citys_blessing(&self, player: Player) -> bool {
        self.citys_blessing[player.index()]
    }
    fn ability_origin(&self, id: CardId) -> Option<u64> {
        if self.object(id).zone != Zone::Battlefield {
            return None;
        }
        let object = self.reference(id);
        self.entry_projection
            .as_ref()
            .and_then(|p| {
                legality_work::rows(&p.copy_origins)
                    .iter()
                    .find(|(source, _)| *source == object)
            })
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
        if self.entry_projection.as_ref().map_or_else(
            || self.game.state.manifest.is_none(),
            |projection| projection.manifested.is_empty(),
        ) {
            return false;
        }
        self.projected_face_down_physical(self.reference(id))
            .is_some()
    }
    fn temporary_copy_rows_state(&self) -> &temporary_copy::Rows {
        self.entry_projection
            .as_ref()
            .map_or(&self.game.state.temporary_copies, |p| &p.temporary_copies)
    }
    fn temporary_copy_view(&self, object: ObjectRef) -> Option<TemporaryCopyView> {
        let mut view = ability_evaluation::temporary_copy_by_reference(self, object)?.view();
        view.layers.retain(|layer| {
            layer
                .deadline
                .source_applies(object, |id| self.object(id), self.roles())
        });
        view.active_origin = view.layers.last()?.origin;
        Some(view)
    }
    fn stored_recipe(&self, id: CardId) -> Option<CopyRecipe> {
        self.copy_recipes.as_ref()?;
        ability_evaluation::copy_recipe_row(self, self.reference(id))
    }
    fn copy_rows_state(&self) -> &copies::Rows {
        &self.copy_recipes
    }
    fn static_sources(&self) -> &[CardId] {
        self.entry_projection.as_ref().map_or_else(
            || self.game.state.static_sources.as_slice(),
            |p| p.static_sources.as_slice(),
        )
    }
    fn trigger_multiplier_sources(&self) -> &[CardId] {
        self.entry_projection.as_ref().map_or_else(
            || self.game.trigger_multiplier_sources(),
            |projection| projection.static_sources.as_slice(),
        )
    }
    fn attachment_sources(&self) -> &[CardId] {
        self.entry_projection.as_ref().map_or_else(
            || self.game.state.attachment_sources.as_slice(),
            |p| p.attachment_sources.as_slice(),
        )
    }
    fn has_attachment_sources(&self) -> bool {
        self.entry_projection.as_ref().map_or_else(
            || !self.game.state.attachment_sources.is_empty(),
            |p| !p.attachment_sources.is_empty(),
        )
    }
    fn roles(&self) -> Option<&roles::RoleState> {
        self.entry_projection
            .as_ref()
            .map(|p| &p.roles)
            .or(self.game.state.roles.as_deref())
    }
    fn entry_rows(&self) -> &entry_choices::Rows {
        self.entry_projection
            .as_ref()
            .map_or(&self.game.state.entry_values, |p| &p.entry_values)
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
    fn permanents_sacrificed(&self, player: Player) -> u64 {
        self.permanents_sacrificed[player.index()]
    }
    fn zone_change_turn_history(&self) -> turn_facts::ZoneChangeTurnHistory {
        self.zone_change_turn_history.clone()
    }
    fn visit_active_borrowed_uses(&self, record: &mut dyn FnMut(ObjectRef, u64)) {
        for &(source, slot) in &self.borrowed_uses {
            record(source, slot);
        }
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
        self.entry_projection
            .as_ref()
            .and_then(|projection| projection.token_game.as_deref())
            .unwrap_or(self.game)
    }
    fn object(&self, id: CardId) -> &Object {
        // Both tables already meter point access. Read only the selected
        // row. Looking up the physical fallback eagerly doubles the cost in
        // payment windows that revisit an overlay for every legal color.
        match self.resource_by_id[id as usize] {
            usize::MAX => &self.game.state.objects[id as usize],
            index => &self.resources[index].object,
        }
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
        live_counters::in_world(self, &self.named_counters, id)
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
    fn player_damage_history(&self) -> &[PlayerDamageHistoryView] {
        self.damage_history.as_ref().map_or_else(
            || self.game.damage_to_players_this_turn(),
            |history| history.damage_to_players.as_slice(),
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
            .get(self.resource_by_id[id as usize])
            .is_some_and(|resource| resource.attacking && resource.object.zone == Zone::Battlefield)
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
    /// Index of this mode's first equivalent producer before action ordering.
    proof: usize,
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

    // The key identifies the exact offered mode. A second grant from
    // the same source need not have the same cost.
    fn sacrifices_granted_source(&self) -> bool {
        self.ability.is_none()
            && self.grantor.is_some()
            && self
                .output
                .as_ref()
                .is_some_and(|o| o.instance.ability == Card::GRANTED_SACRIFICE_MANA)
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
/// Visit the bounded payment witnesses, stopping at the first accepted one.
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
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn concrete_payment(payment: [u64; 6]) -> Mana {
    payment.map(|n| u32::try_from(n).capacity("mana payment exhausted"))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn reserve_obligations<W: CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
    object: Option<&Object>,
    words: impl FnOnce(ObjectRef) -> TextChanges,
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
        if let Some((_, land_filter)) = spec.kind.return_land_group() {
            return additional_costs::land_return_candidate(
                world,
                goal.actor,
                reference,
                land_filter,
            );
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
                    goal.source
                        .as_ref()
                        .map_or_else(TextChanges::default, |(source, ..)| words(*source)),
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
                    || world.snow(reference.card),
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
            let ability = definition.activation(*index);
            (!ability.cost.exile_self || !world.graveyard_exile_prohibited(source.card))
                && (!ability.puts_source_on_library_bottom()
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
    source_tap_committed: bool,
) -> bool {
    let Some((source, index, counters, definition, slot, _)) = goal.source.as_ref() else {
        return true;
    };
    let mut readiness = *definition.activation(*index);
    if source_tap_committed {
        readiness.cost.tap = false;
    }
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
    if let Some(object) = current {
        let mut ready_object = *object;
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
        !requires_source(ability)
            && activations::player_counter_cost_available(world, goal.actor, ability)
    }
}

#[cfg(feature = "test-support")]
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
        .or_rollback("activation gain upper"); // mana_options always includes the primary cost.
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

// Independent upper bounds are kept for the historical pruning tests.
// The runtime never speculates about a future mana inventory.
#[cfg(feature = "test-support")]
#[rustmage_test_access::fixture]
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
                card.static_fragments()
                    .map(move |fragment| (card, fragment))
            })
            .filter_map(|(card, fragment)| match *fragment {
                crate::cards::StaticAbilityFragment::TapMana { production, .. } => Some(production),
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
            | ManaProduction::GraveyardCardColors
            | ManaProduction::LandManaColors { .. }
            | ManaProduction::BasicLandManaColors
            | ManaProduction::SourceColorsWithOtherActivation
            | ManaProduction::SourceColors
            | ManaProduction::CommanderIdentity
            | ManaProduction::TapLegendaryPermanentColor
            | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor => {
                ManaProduction::any_color(1)
            }
            ManaProduction::ChoiceStat { colors, .. } => ManaProduction::Choice {
                mask: colors,
                amount: u32::MAX,
            },
            ManaProduction::ControlledLandManaTypes { with_plus_one, .. } => {
                ManaProduction::Choice {
                    mask: 0b11_1111,
                    amount: u32::from(with_plus_one.unwrap_or(1).max(1)),
                }
            }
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
                    u32::try_from(self.resource_by_id.len()).unwrap_or(u32::MAX);
                ManaProduction::Fixed(mana)
            }
            ManaProduction::MonocoloredPermanentColors
            | ManaProduction::CraftMaterialColors
            | ManaProduction::ColorsAmongControlledPermanents => {
                ManaProduction::Fixed([1, 1, 1, 1, 1, 0])
            }
            ManaProduction::ChosenColor(amount) => {
                ManaProduction::Fixed([amount, amount, amount, amount, amount, 0])
            }
            value => value,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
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
        let needs_convoke_resources = matches!(purpose, mana_lots::Purpose::Spell(spell) if convoke::spell_potential(self, &spell));
        self.convoke |= needs_convoke_resources;
        let needs_improvise_resources = matches!(purpose, mana_lots::Purpose::Spell(spell) if improvise::potential(self, spell.card));
        let needs_delve_resources = matches!(purpose, mana_lots::Purpose::Spell(spell) if delve::potential(self, spell.card));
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

    fn push_resource(&mut self, resource: Resource) {
        self.resource_by_id[resource.id as usize] = self.resources.len();
        self.resources.push(resource);
    }

    /// Retain each new witness once in object order, without looking up
    /// every ID in the growing projection or rescanning all attackers.
    /// An object absent from the projection still has its real game value.
    fn include_missing_resources(&mut self, include: impl Fn(CardId, &Object) -> bool) {
        if self.resources.len() == self.resource_by_id.len() {
            return;
        }
        let state = &self.game.state;
        let mut indexed = legality_work::table((false, false), state.objects.len());
        for r in &self.resources {
            indexed[r.id as usize].0 = true;
        }
        for attacker in &state.attackers {
            indexed[attacker.card as usize].1 = true;
        }
        for (id, (object, (present, attacking))) in state.objects.iter().zip(indexed).enumerate() {
            let id = id as CardId;
            if !present && include(id, object) {
                self.push_resource(Resource {
                    id,
                    object: *object,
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
            mana_lots::Purpose::Spell(spell) => convoke::spell_available(self, self.actor, &spell),
            _ => self.convoke,
        }
    }
    fn set_tap_payment(&mut self, payment: Option<waterbend::TapPayment>) {
        if self.activation_tap_payment != payment {
            self.activation_tap_payment = payment;
            self.set_purpose(self.purpose);
        }
    }

    pub(super) fn has_contributions(&self) -> bool {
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
                ability_evaluation::face_down_row(self, &projection.manifested, object, |row| row.0)
                    .map(|row| row.1)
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
                || {
                    index.map(|index| {
                        self.copy_recipes.as_ref().or_rollback("copy recipes")[index].recipe
                    })
                },
                |row| row.original_recipe,
            );
        if let Some(index) = index {
            self.copy_recipes
                .as_mut()
                .or_rollback("copy recipes")
                .remove(index);
        }
        // Restore the component's own identity, as in commit_planned_zone_move.
        let retained = if let Some(merged) = merge {
            merged.anchor_recipe.as_deref().copied()
        } else if from == Zone::Battlefield
            && recipe.is_none()
            && self.object(after.card).is_copy_token()
        {
            // A face-down token's creation recipe stays with the old incarnation
            // even if its last temporary copy layer has expired under the mask.
            let masked = ability_evaluation::masked_copy_recipe(self.game, before).copied();
            if masked.is_none() && self.object(after.card).card.is_token() {
                // A fixed token needed the token marker only while face down.
                self.resources[self.resource_by_id[after.card as usize]]
                    .object
                    .copy_kind = CopyKind::None;
            }
            masked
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
        legality_work::charge(game.state.objects.len());
        #[cfg(feature = "test-support")]
        if goal
            .source
            .as_ref()
            .is_some_and(|(_, slot, _, definition, ..)| {
                definition.activation(*slot).crew_minimum().is_some()
            })
        {
            TEST_CREW_FUNDING_ROWS.set(TEST_CREW_FUNDING_ROWS.get() + game.state.objects.len());
        }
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
        // Index the battlefield once, including recipients without printed
        // mana abilities. Looking up every grant, link, attachment or combat
        // participant for every candidate would multiply independent lists.
        let inheritance_possible = inherited_activations::has_provider(game);
        let life_replacement_possible = game.state.objects.providers().any(|(_, object)| {
            object.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                        | StaticAbilityFragment::TransformOnLethalLifeLoss { .. }
                )
            })
        });
        let mut include = legality_work::object_store::ExtraRows::new(game.state.objects.len());
        for link in game
            .state
            .borrowed_links
            .iter()
            .flat_map(|links| links.iter())
        {
            if link.shared {
                include.insert(link.exiled.card as usize);
            }
        }
        for reference in game
            .enlist_contributors()
            .chain(game.chosen_attack_exertions())
        {
            include.insert(reference.card as usize);
        }
        if let Some(request) = game.plot_payment() {
            include.insert(request.object.card as usize);
        }
        if let Some((r, _)) = goal.reserve {
            include.insert(r.card as usize);
        }
        if let Some((r, ..)) = &goal.source {
            include.insert(r.card as usize);
        }
        let mut attacking = legality_work::table(false, game.state.objects.len());
        let mut unblocked = legality_work::table(false, game.state.objects.len());
        for attacker in &game.state.attackers {
            attacking[attacker.card as usize] = true;
            unblocked[attacker.card as usize] = !attacker.blocked;
        }
        let mut controlled_permanents = [0; 2];
        let resources: Vec<_> = game
            .state
            .objects
            .funding_rows(&include, life_replacement_possible)
            .filter(|(id, object)| {
                include.contains(*id)
                    || object.zone == Zone::Battlefield
                    || object.zone == Zone::Command && object.card.is_emblem()
                    || object.zone == Zone::Library && life_replacement_possible && object.is_card()
                    || object.zone == Zone::Graveyard
                        && object.owner == goal.actor
                        && object.is_card()
                    || object.zone == Zone::Hand
                        && object.owner == goal.actor
                        && object.card.activations().iter().any(|a| {
                            a.source_zone() == object.zone && a.mana_production().is_some()
                        })
            })
            .map(|(id, object)| {
                if object.zone == Zone::Battlefield {
                    controlled_permanents[object.controller.index()] += 1;
                }
                Resource {
                    id: id as CardId,
                    attacking: attacking[id],
                    object: *object,
                }
            })
            .collect();
        let mut resource_by_id = legality_work::table(usize::MAX, game.state.objects.len());
        for (slot, resource) in resources.iter().enumerate() {
            resource_by_id[resource.id as usize] = slot;
        }
        let mut result = Self {
            resource_by_id: resource_by_id.into(),
            unblocked: unblocked.into(),
            prospective_entrant: None,
            enduring_story: game.state.players.each_ref().map(|p| p.enduring_story),
            citys_blessing: game.state.players.each_ref().map(|p| p.citys_blessing),
            controlled_permanents,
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
                            | EffectChoiceKind::ReturnBasicLands(_)
                            | EffectChoiceKind::ReturnLands(_)
                            | EffectChoiceKind::ExileGraveyardRange { .. }
                            | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                            | EffectChoiceKind::ExileGraveyardCards(_)
                            | EffectChoiceKind::ExileHandCardsOfColor { .. }
                            | EffectChoiceKind::DiscardCards(_)
                            | EffectChoiceKind::DiscardXCards(Some(_))
                    ) {
                        return None;
                    }
                    Some((spec, a.additional_group.as_deref()?.clone()))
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
                .map_or_else(Vec::new, |g| g.to_vec())
                .into(),
            graveyard_borrowing: game.state.graveyard_borrowing.clone(),
            borrowed_slots: game.state.borrowed_slots.clone(),
            self_grant_uses: Default::default(),
            borrowed_uses: game
                .state
                .borrowed_uses
                .as_ref()
                .map_or_else(Vec::new, |rows| {
                    rows.iter()
                        .filter(|row| row.lifetime || row.turn == game.state.turn)
                        .map(|row| (row.source, row.slot))
                        .collect()
                })
                .into(),
            game,
            inheritance_possible,
            hidden_library_tops: 0,
            convoke,
            activation_tap_payment,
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
            permanents_sacrificed: game
                .state
                .players
                .each_ref()
                .map(|p| p.permanents_sacrificed_this_turn),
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
            lots: game.mana_lots(goal.actor).into(),
            purpose: game.funding_purpose(goal),
            payment_source: goal.source.as_ref().map(|(source, ..)| *source),
            payment_mana_life_increase: game.mana_activation_life_increase_for_goal(goal),
            required_face_up: game.face_up_payment().map(|request| request.object),
            required_plot_payment: match game.state.pending {
                Pending::PlotPayment { player }
                    if player == goal.actor && goal.source.is_none() =>
                {
                    game.plot_payment()
                }
                _ => None,
            },
            contributors: game.contributor_requirement(goal),
            payment_departures: Default::default(),
            watched_sources: Default::default(),
            life: game.state.players[goal.actor.index()].life,
            other_life: game.state.players[goal.actor.other().index()].life,
            life_replacement_possible,
            resources: resources.into(),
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
        result
    }
    fn reserved_costs_payable(&self, goal: &FundingGoal) -> bool {
        goal.source_sacrifice_payable(self)
            && goal.reserved_object_payable(self)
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
                } else if additional_costs::exiles_from_graveyard(kind) {
                    group
                        .iter()
                        .all(|r| !self.graveyard_exile_prohibited(r.card))
                } else {
                    true
                }
            })
    }

    // Both printed and acquired abilities must have a way to pay the full
    // nonmana cost, including other creatures for crew and saddle.
    fn nonmana_obligations_payable(&self, goal: &FundingGoal) -> bool {
        goal.activation_life_payable(self)
            && self.obligations(goal)
            && self.reserved_costs_payable(goal)
            && self.contributors.as_ref().is_none_or(|c| c.payable(self))
    }

    fn obligations(&self, goal: &FundingGoal) -> bool {
        self.obligations_with_source_tap(goal, goal.source_tap_committed(self.game))
    }

    fn obligations_with_source_tap(&self, goal: &FundingGoal, source_tap_committed: bool) -> bool {
        let source = goal
            .source
            .as_ref()
            .and_then(|(r, ..)| self.resources.iter().find(|s| s.id == r.card));
        let reserve = goal
            .reserve
            .and_then(|(r, _)| self.resources.iter().find(|s| s.id == r.card));
        (self.cast_costs.is_some()
            || self.cost_group.as_ref().is_none_or(|(spec, group)| {
                if !additional_costs::discard_group_matches(self, spec.kind, group) {
                    return false;
                }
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
                if let Some((amount, land_filter)) = spec.kind.return_land_group() {
                    let eligible = |object| {
                        additional_costs::land_return_candidate(
                            self,
                            goal.actor,
                            object,
                            land_filter,
                        )
                    };
                    if !group.iter().copied().all(eligible) {
                        return false;
                    }
                    let amount = amount as usize;
                    return land_filter == crate::cards::LandReturnFilter::Snow
                        || group.len() == amount
                        || (group.len() < amount
                            && self
                                .resources
                                .iter()
                                .map(|row| self.reference(row.id))
                                .filter(|object| eligible(*object))
                                .take(amount)
                                .count()
                                == amount);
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
                            goal.source
                                .as_ref()
                                .map_or_else(TextChanges::default, |(source, ..)| {
                                    self.cost_words(*source)
                                }),
                            goal.actor,
                            o,
                            goal.source.as_ref().is_some_and(|(source, ..)| source == r),
                            ability_world::CharacteristicWorld::kinds(self, r.card),
                            ability_world::CharacteristicWorld::mana_value(self, r.card),
                            || {
                                self.keywords(&Resource {
                                    id: r.card,
                                    attacking: ability_world::CharacteristicWorld::attacking(
                                        self, r.card,
                                    ),
                                    object: *o,
                                })
                            },
                            ability_world::CharacteristicWorld::subtypes(self, r.card),
                            ability_world::CharacteristicWorld::name(self, r.card),
                            || ability_world::CharacteristicWorld::colors(self, r.card),
                            || ability_world::CharacteristicWorld::legendary(self, r.card),
                            || ability_world::CharacteristicWorld::suspected(self, r.card),
                            || ability_world::CharacteristicWorld::snow(self, r.card),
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
                    || self.unblocked[r.card as usize]
                        && self.game.ninjutsu_source(goal.actor, r)
                        && ability_world::CharacteristicWorld::attacking(self, r.card))
                    && (spec.kind.payment_kind() != EffectChoiceKind::DiscardLegendary
                        || ability_world::CharacteristicWorld::legendary(self, r.card))
                    && (spec.kind.payment_kind() != EffectChoiceKind::DiscardMatchingLegendary
                        || additional_costs::legendary_name_match(self, goal.actor, r.card))
            })
            && reserve_obligations(
                self,
                goal,
                reserve.map(|r| &r.object),
                |source| self.cost_words(source),
                |_| self.keywords(reserve.or_rollback("reserved resource")),
            )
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
                source_tap_committed,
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
            .union(
                ability_world::CharacteristicWorld::additional_creature_keywords(self, target.id),
            )
            .union(ability_world::CharacteristicWorld::placement_history_keywords(self, target.id));
        if target.object.zone == Zone::Battlefield {
            for source in &self.resources {
                if source.object.zone != Zone::Battlefield
                    && !(source.object.zone == Zone::Command && source.object.card.is_emblem())
                {
                    continue;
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
                            StaticAbilityFragment::AttachmentKeywords(grant)
                                if self.attached(self.reference(source.id), target.id) =>
                            {
                                keywords = keywords.union(source.object.text_changes.keywords(grant));
                            }
                            StaticAbilityFragment::AttachmentConditionalBonus { condition, bonus }
                                if bonus.keywords != Keywords::NONE
                                    && self.attached(self.reference(source.id), target.id)
                                    && self.stat_value(condition, source) != 0 =>
                            {
                                keywords = keywords.union(bonus.keywords);
                            }
                            StaticAbilityFragment::KeywordGrant(grant)
                            | StaticAbilityFragment::StaticRuleGrant(grant) => {
                                let same = target.id == source.id
                                    && target.object.generation == source.object.generation;
                                if (!grant.source_only() || same)
                                    && grant.matches_characteristics_with(
                                        target.object.card,
                                        target.object.is_token(),
                                        self.kinds(target),
                                        || self.granted_subtypes(target.id),
                                        target.object.controller == source.object.controller,
                                        same,
                                        || target.attacking,
                                        source.object.controller == self.active,
                                    )
                                    && grant
                                        .condition
                                        .is_none_or(|value| self.stat_value(value, source) != 0)
                                {
                                    keywords = keywords.union(source.object.text_changes.keywords(grant.keywords));
                                }
                            }
                            StaticAbilityFragment::CounterKeywords(grant)
                            | StaticAbilityFragment::CounterRule(grant) => {
                                if let Some(value) = ability_evaluation::counter_keywords(
                                    self, self.reference(source.id), target.id, grant,
                                ) {
                                    keywords = keywords.union(value);
                                }
                            }
                            StaticAbilityFragment::ControlledTransformedKeywordsAndWard {
                                other,
                                keywords: grant,
                                ..
                            } if self.controlled_transformed_matches(
                                self.reference(source.id), target.id, other,
                            ) => {
                                keywords = keywords.union(grant);
                            }
                            StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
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
                            StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(grant)
                                if ability_world::CharacteristicWorld::controlled_multicolored_creature(self, self.reference(source.id), target.id) => {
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
                            _ => (),
                        }
                    }
                }
            }
        }
        keywords
    }
    fn guard_available(
        &self,
        mut guard: ActivationGuard,
        source: CardId,
        actor: Player,
        words: TextChanges,
    ) -> bool {
        while let ActivationGuard::OncePerIncarnation(inner) = guard {
            guard = *inner;
        }
        match guard {
            ActivationGuard::OncePerIncarnation(_) => unreachable!(),
            ActivationGuard::AttachedToCreature => equipment::attached_to_creature(self, source),
            ActivationGuard::SourceLacksKeyword(keyword) => {
                !characteristic_query::CharacteristicQuery::in_world(self)
                    .keywords(source)
                    .contains(keyword)
            }
            ActivationGuard::SourceHasColor(color) => {
                CharacteristicWorld::colors(self, source) & (1 << words.color(color).index()) != 0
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
            ActivationGuard::Never => false,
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
            ActivationGuard::SourceCurrentlyAttacking => {
                ability_world::CharacteristicWorld::attacking(self, source)
            }
            ActivationGuard::SourceAttackedThisTurn | ActivationGuard::Boast => {
                ability_evaluation::attacked(self.game, self.reference(source))
            }
            ActivationGuard::ControlCreatureToughnessAtLeast(minimum) => {
                activations::controls_tough_creature(self, actor, minimum)
            }
            ActivationGuard::StatAtLeast { value, minimum } => {
                self.game
                    .stat_value_in_world(self, value, self.reference(source), actor)
                    >= i128::from(minimum)
            }
            ActivationGuard::SourceEnteredOrControlsBasicLand => {
                ability_world::CharacteristicWorld::entered_this_turn(self, self.reference(source))
                    || ability_world::CharacteristicWorld::controls_basic_land(self, actor)
            }
            guard @ ActivationGuard::HandSizeEither(..) => {
                let count =
                    ability_world::CharacteristicWorld::hand_card_counts(self)[actor.index()];
                guard.allows_hand_size(count)
            }
            ActivationGuard::OwnTurn => self.active == actor,
            ActivationGuard::OwnUpkeep => {
                self.active == actor && self.game.state.step == Step::Upkeep
            }
            ActivationGuard::EndCombat => self.game.state.step == Step::EndCombat,
            ActivationGuard::OwnTurnAfterOpponentLifeLoss => {
                self.active == actor && self.life_lost[actor.other().index()] > 0
            }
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
            ActivationGuard::SubtypeEnteredUnderYourControl(types) => {
                self.game.subtype_entered_under_control(actor, types)
            }
            ActivationGuard::ControlSubtypeAny(types) => self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == actor
                    && types.iter().any(|s| {
                        self.granted_subtypes(r.id)
                            .has(r.object.card, words.subtype(s))
                    })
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
                    && ability.mana_production().is_some()
                    && ability.source_zone() == object.zone
                    && if object.card.grants_activation(*index as u16) {
                        ability_world::CharacteristicWorld::source_activation_template_available(
                            self,
                            id,
                            *index as u16,
                        )
                    } else {
                        ability_world::CharacteristicWorld::printed_mana_abilities_available(
                            self, id,
                        )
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
    /// Project only a single, self-contained mana activation. In particular
    /// never walk the pool or compute an allocation for the source itself.
    /// A source needing an input payment is activated at priority instead.
    fn moves(&self, goal: &FundingGoal) -> Vec<FundingMove> {
        self.mana_moves_for(goal, None, None).steps
    }
    // SourceClasses bounds activations by physical permanents and spells by
    // equivalent classes. Only combine them when both cover the whole board.
    fn fits_source_window(&self) -> bool {
        self.controlled_permanents[self.actor.index()] <= sources::MAX_CLASSES
    }

    fn priority_moves(&self, goal: &FundingGoal) -> ManaMoves {
        if goal.source.is_some() && self.fits_source_window() {
            // Discover every producer before reserving the source tap. Keep
            // the mana goal and its goal_specific flag for variable amounts.
            let unreserved = FundingGoal {
                actor: goal.actor,
                required: goal.required,
                generic: goal.generic,
                source: None,
                reserve: None,
            };
            self.mana_moves_for(&unreserved, None, None)
        } else {
            self.mana_moves_for(goal, None, None)
        }
    }

    fn mana_moves_for(
        &self,
        goal: &FundingGoal,
        only: Option<usize>,
        proposed: Option<&Action>,
    ) -> ManaMoves {
        ability_evaluation::during_visit(self, || self.collect_mana_moves(goal, only, proposed))
    }
    fn collect_mana_moves(
        &self,
        goal: &FundingGoal,
        only: Option<usize>,
        proposed: Option<&Action>,
    ) -> ManaMoves {
        if !self.mana_window_open(goal) {
            return ManaMoves::default();
        }
        let mut moves: Vec<FundingMove> = Vec::new();
        let mut goal_specific = false;
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let actual_active;
        let active = if let Some(keys) = self.active_mana_keys.as_deref() {
            keys
        } else {
            actual_active = self.game.active_mana_activation_keys();
            &actual_active
        };
        let simple_life = ordinary_mana::life_costs_simple(self, goal.actor);
        // A resolved template has a separate activation history per timestamp.
        // Its guard and use check may consult global rules. Bound the total
        // number of those checks before visiting any sources.
        let grants = self
            .game
            .state
            .self_granted_abilities
            .as_deref()
            .map(|grants| grants.as_slice())
            .filter(|g| g.len() <= cast_cost_planning::MAX_DEPARTURES)
            .unwrap_or_default();
        let mut classes = sources::SourceClasses::new(self, goal, active);
        let mut spans = legality_work::table(0usize..0, self.resources.len());
        for resource in 0..only.map_or(self.resources.len(), |i| i + 1) {
            let Some(first) = classes.representative(self, resource) else {
                continue;
            };
            if only.is_some_and(|selected| selected != resource) {
                continue;
            }
            let entry = &self.resources[resource];
            let object = &entry.object;
            let id = entry.id;
            if first != resource && only.is_none() {
                for i in spans[first].clone() {
                    let step = moves[i].for_copy(
                        resource,
                        self.reference(self.resources[first].id),
                        self.reference(id),
                    );
                    moves.push(step);
                }
                continue;
            }
            let start = moves.len();
            #[cfg(feature = "test-support")]
            TEST_SOURCE_PROBES.set(TEST_SOURCE_PROBES.get() + 1);
            if self.named_activation_generic_increase(id) != 0
                || self.activation_prohibited(goal.actor, id)
            {
                continue;
            }
            let extra_life = self.mana_activation_life_increase(id);
            if extra_life != 0
                && (i128::from(extra_life) > self.life
                    || !simple_life
                    || !life_loss::cost_payment_allowed(
                        self,
                        life_loss::CostKind::ManaActivation,
                        i128::from(extra_life),
                    ))
            {
                continue;
            }
            let source = self.reference(id);
            let origin = self.ability_origin(id);
            let definition = object.card;
            let printed = query.printed_mana_abilities_available(id);
            let tap_ready = !object.tapped
                && !goal.reserves_source_tap(source)
                && (!object.summoning_sick
                    || query.kinds(id) & 1 == 0
                    || self.activation_keywords(id).contains(Keywords::HASTE));
            let mut offer = |recipe: ManaProduction,
                             ability: Option<u16>,
                             key: mana_announcements::ManaActivationKey,
                             late: bool,
                             granted: Option<ObjectRef>,
                             counters: Counters| {
                if active.contains(&key) {
                    return;
                }
                if auto_tap::limits::active() && !auto_tap::deterministic_output(recipe) {
                    auto_tap::limits::hand_off();
                }
                // Counter outputs below are concrete allocations of the
                // ability's tagged recipe. Keep its original spending limits.
                let printed = if counters.is_empty() {
                    recipe
                } else {
                    key.definition
                        .activation(key.ability)
                        .mana_production()
                        .or_rollback("counter mana")
                };
                let words = if key.self_grant.is_some() {
                    TextChanges::default()
                } else if let Some(grantor) = granted.filter(|_| ability.is_some()) {
                    self.object(grantor.card).text_changes
                } else {
                    object.text_changes
                };
                let quality = mana_lots::quality_from_world(self, printed, id).map(|q| {
                    if ability.is_some() {
                        q.with_definition(key.definition).with_words(words)
                    } else {
                        q
                    }
                });
                recipe.visit_at_start_with_fixed_choice(self, id, words, late, |production| {
                    moves.push(FundingMove {
                        resource,
                        proof: moves.len(),
                        ability,
                        mana_activation_life_increase: extra_life,
                        grantor: granted,
                        borrowed: None,
                        self_grant: key.self_grant.map(|time| (key.definition, time)),
                        payment: [0; 6],
                        counters: counters.clone(),
                        production,
                        quality,
                        allocation: Vec::new(),
                        external: None,
                        frozen: ((granted.is_some() || key.self_grant.is_some())
                            && ability.is_some())
                        .then(|| {
                            Box::new(FrozenFundingActivation {
                                definition: key.definition,
                                borrowed_slot: None,
                                began_as_artifact: self.is_exact_artifact_permanent(source),
                            })
                        }),
                        output: (granted.is_some()
                            || !matches!(recipe.base(), ManaProduction::Fixed(_)))
                        .then(|| {
                            Box::new(mana_output::ManaOutput::new(
                                self, recipe, words, production, key, goal.actor, quality,
                            ))
                        }),
                    });
                    false
                });
            };
            let key = |ability, grant| mana_announcements::ManaActivationKey {
                source,
                definition,
                ability,
                borrowed_slot: None,
                self_grant: None,
                source_origin: origin,
                grant,
            };
            // A life increase changes how the grant is announced. Its
            // mana and tap still belong to the same physical source.
            // A direct auto-tap trace cannot open a child activation.
            if tap_ready
                && proposed
                    .is_none_or(|a| extra_life == 0 && matches!(a, Action::TapGrantedMana { .. }))
            {
                for grant in query.mana_grants(id).into_iter().take(sources::MAX_GRANTS) {
                    if !ordinary_mana::recipe(grant.production)
                        || grant.sacrifice && self.sacrifice_payment_prohibited(id)
                        || proposed.is_some_and(|a| !matches!(a, Action::TapGrantedMana{grantor,..} if *grantor == grant.source)
                            || !auto_tap::deterministic_output(grant.production))
                    {
                        continue;
                    }
                    let index = if grant.sacrifice {
                        Card::GRANTED_SACRIFICE_MANA
                    } else {
                        Card::GRANTED_TAP_MANA
                    };
                    let target = (
                        grant.source,
                        self.definition(grant.source.card),
                        self.ability_origin(grant.source.card),
                    );
                    offer(
                        grant.production,
                        None,
                        key(index, Some(target)),
                        grant.sacrifice || extra_life != 0,
                        Some(grant.source),
                        Counters::default(),
                    );
                }
            }
            for row in grants.iter().filter(|row| {
                row.recipient == source
                    && row
                        .expires_turn
                        .is_none_or(|turn| turn == self.game.state.turn)
            }) {
                let Some(index) = row.kind.activation() else {
                    continue;
                };
                let giver = row.granting_card;
                let ability = giver.activation(index);
                if !ordinary_mana::activation(giver, index, ability)
                    || ability.cost.tap && !tap_ready
                    || ability.cost.sacrifice && self.sacrifice_payment_prohibited(id)
                    || ability.cost.life != 0 && !simple_life
                    || i128::from(ability.cost.life) + i128::from(extra_life) > self.life.max(0)
                    || !life_loss::activation_payment_allowed(
                        self,
                        ability,
                        ActivationCostRoute::Printed,
                        extra_life,
                    )
                    || !self.guard_available(ability.guard, id, goal.actor, TextChanges::default())
                    || giver.activation_snow_cost(index) != 0
                    || !query.self_grant_available(source, row.timestamp)
                    || self.self_grant_activation_used(
                        source,
                        row.timestamp,
                        giver,
                        index,
                        goal.actor,
                    )
                {
                    continue;
                }
                let recipe = ability
                    .mana_production()
                    .or_rollback("ordinary mana production");
                let template = mana_announcements::ManaActivationKey {
                    definition: giver,
                    self_grant: Some(row.timestamp),
                    source_origin: Some(row.timestamp),
                    ..key(index, None)
                };
                offer(
                    recipe,
                    Some(index),
                    template,
                    self.fixed_mana_choice_can_be_late(id, giver, index),
                    None,
                    Counters::default(),
                );
            }
            if proposed.is_none_or(|a| matches!(a, Action::AnnounceGrantedManaTemplate { .. })) {
                for (grant, index) in query.mana_templates(id).take(sources::MAX_GRANTS) {
                    let giver = grant.granting_card;
                    let ability = giver.activation(index);
                    if !ordinary_mana::activation(giver,index,ability)
          || ability.cost.tap && !tap_ready
          || ability.cost.sacrifice && self.sacrifice_payment_prohibited(id)
          || ability.cost.life!=0 && !simple_life
          || i128::from(ability.cost.life)+i128::from(extra_life)>self.life.max(0)
          || !life_loss::activation_payment_allowed(self,ability,ActivationCostRoute::Printed,extra_life)
          || !self.guard_available(ability.guard,id,goal.actor,self.object(grant.source.card).text_changes)
          || giver.activation_snow_cost(index)!=0
          || proposed.is_some_and(|a|!matches!(a,Action::AnnounceGrantedManaTemplate{source:r,grantor,ability,..} if *r==source && *grantor==grant.source && *ability==index))
       {continue;}
                    let recipe = ability
                        .mana_production()
                        .or_rollback("ordinary mana production");
                    let origin = self.ability_origin(grant.source.card);
                    let template = mana_announcements::ManaActivationKey {
                        definition: giver,
                        source_origin: origin,
                        ..key(index, Some((grant.source, giver, origin)))
                    };
                    offer(
                        recipe,
                        Some(index),
                        template,
                        self.fixed_mana_choice_can_be_late(id, giver, index),
                        Some(grant.source),
                        Counters::default(),
                    );
                }
            }
            if tap_ready
                && printed
                && proposed.is_none_or(|a| {
                    matches!(a, Action::TapMana { .. } | Action::ActivateMana { .. })
                })
                && let Some(color) = query.intrinsic_mana(id)
            {
                let mut production = [0; 6];
                production[color] = 1;
                offer(
                    ManaProduction::Fixed(production),
                    (extra_life != 0).then(|| Card::intrinsic_mana_activation_index(color)),
                    key(Card::intrinsic_mana_activation_index(color), None),
                    false,
                    None,
                    Counters::default(),
                );
            }
            for (index, ability) in definition.activations().iter().enumerate() {
                let index = index as u16;
                if definition.self_granted_activation_template(index)
                    || !ordinary_mana::activation(definition, index, ability)
                    || ability.cost.tap && !tap_ready
                    || ability.cost.sacrifice && self.sacrifice_payment_prohibited(id)
                    || ability.cost.life != 0 && !simple_life
                    || extra_life != 0
                        && i128::from(extra_life) + i128::from(ability.cost.life) > self.life
                    || definition.activation_snow_cost(index) != 0
                {
                    continue;
                }
                let recipe = ability
                    .mana_production()
                    .or_rollback("ordinary mana production");
                let from_template = definition.grants_activation(index);
                if (if from_template {
                    !self.source_activation_template_available(id, index)
                } else {
                    !printed
                }) || proposed.is_some_and(|a| {
                    if ability.variable_counter_mana().is_some() {
                        !matches!(a, Action::ActivateMana{ability,..} | Action::AnnounceMana{ability,..} if *ability == index)
                    } else {
                        !matches!(a, Action::ActivateMana{ability,..} if *ability == index)
                            || !auto_tap::deterministic_output(recipe)
                    }
                }) || active.is_empty()
                    && goal
                        .source
                        .as_ref()
                        .is_some_and(|(pending, slot, _, card, borrowed, ..)| {
                            *card == definition
                                && borrowed.is_none()
                                && *pending == source
                                && *slot == index
                        })
                    || !life_loss::activation_payment_allowed(
                        self,
                        ability,
                        ActivationCostRoute::Printed,
                        extra_life,
                    )
                    || !self.guard_available(ability.guard, id, goal.actor, object.text_changes)
                    || !Game::object_activation_available_with_kinds(
                        self,
                        id,
                        object,
                        self.counter_amounts(id),
                        self.kinds(entry),
                        self.life,
                        ability,
                        usize::from(index),
                        goal.actor,
                        false,
                    )
                {
                    continue;
                }
                let grant = from_template.then_some((source, definition, origin));
                if let Some((kind, mask)) = ability.variable_counter_mana() {
                    let receipt = mana_tap_bonus::capture(self, goal.actor, id, false)
                        .with_event_effects(self, goal.actor, Some(source));
                    let domain = source_counter_cost::CounterMana::new(
                        mask,
                        self.projected_mana_split_capacity(&receipt),
                    );
                    let maximum = domain.limit(self.counter_count(id, kind));
                    let preferred = if mask.is_power_of_two() {
                        [0; 6]
                    } else {
                        goal_specific = true;
                        self.preferred_mana_allocation(goal, &receipt)
                    };
                    let requested = match proposed {
                        Some(Action::ActivateMana { production, .. }) => Some(*production),
                        _ => None,
                    };
                    let mut output_for = |amount: u64| {
                        domain.visit(amount, requested, preferred, |production| {
                            offer(
                                ManaProduction::Fixed(production),
                                Some(index),
                                key(index, grant),
                                false,
                                None,
                                Counters::of(kind, amount),
                            );
                            false
                        });
                    };
                    if let Some(
                        Action::ActivateMana {
                            counter_payment, ..
                        }
                        | Action::AnnounceMana {
                            counter_payment, ..
                        },
                    ) = proposed
                    {
                        let amount = counter_payment.get(kind);
                        if amount <= maximum && *counter_payment == Counters::of(kind, amount) {
                            output_for(amount);
                        }
                    } else if maximum <= 64 {
                        (0..=maximum).rev().for_each(output_for);
                    } else {
                        // Large counter ranges use representatives chosen for
                        // this payment's total and colored requirements.
                        goal_specific = true;
                        let amount_for = |needed| {
                            receipt.unreplaced_required(needed).min(u128::from(maximum)) as u64
                        };
                        // The total requirement covers its color component, and
                        // zero and one already have their own representatives.
                        let amounts = [
                            maximum,
                            amount_for(goal.mana_total()).max(1),
                            amount_for(
                                goal.required
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, _)| mask & (1 << i) != 0)
                                    .map(|(_, &n)| u128::from(n))
                                    .sum(),
                            )
                            .max(1),
                            1,
                            0,
                        ];
                        let mut last = None;
                        for amount in amounts {
                            if last.replace(amount) != Some(amount) {
                                output_for(amount);
                            }
                        }
                    }
                    continue;
                }
                let late = matches!(
                    recipe.base(),
                    ManaProduction::Choice { .. }
                        | ManaProduction::Combination { .. }
                        | ManaProduction::DistinctColorPair { .. }
                        | ManaProduction::LinkedExileCardColor
                        | ManaProduction::GraveyardCardColors
                ) && self.fixed_mana_choice_can_be_late(id, definition, index);
                offer(
                    recipe,
                    Some(index),
                    key(index, grant),
                    late,
                    None,
                    Counters::default(),
                );
            }
            spans[resource] = start..moves.len();
        }
        ManaMoves {
            steps: moves,
            goal_specific,
        }
    }
    fn action_moves(&self, goal: &FundingGoal) -> Vec<FundingMove> {
        let mut moves = self.moves(goal);
        // Prefer payments that cover the most colored symbols. Preserve
        // inventory order among tied sources.
        linear::order(&mut moves, |step| {
            u128::MAX
                - goal
                    .required
                    .iter()
                    .zip(self.mana)
                    .zip(step.production)
                    .map(|((&need, have), amount)| {
                        u128::from(need)
                            .saturating_sub(have)
                            .min(u128::from(amount))
                    })
                    .sum::<u128>()
        });
        moves
    }
    fn can_fund_mana_ability(&self, step: &FundingMove) -> bool {
        !step.has_pending_cost() || self.visit_applied(step, &mut |_| true)
    }
    /// One viability proof per source mode, including a negative result.
    /// Emit each physical action in the requested order.
    fn visit_distinct_actions(
        &self,
        goal: &FundingGoal,
        proposed: Option<&Action>,
        mut viable: impl FnMut(&FundingMove) -> bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        ability_evaluation::during_visit(self, || {
            if let Some(action) = proposed {
                let card = match *action {
                    Action::TapMana { card }
                    | Action::TapGrantedMana { card, .. }
                    | Action::ActivateMana { card, .. }
                    | Action::AnnounceMana { card, .. }
                    | Action::AnnounceGrantedMana { card, .. } => card,
                    Action::AnnounceGrantedManaTemplate { source, .. }
                    | Action::AnnounceSelfGrantedMana { source, .. } => source.card,
                    _ => return false,
                };
                let Some(&index) = self.resource_by_id.get(card as usize) else {
                    return false;
                };
                if index >= self.resources.len() {
                    return false;
                }
                let exact_counter_payment = matches!(action, Action::ActivateMana { ability, .. }
                    if self.resources[index].object.card.activation(*ability)
                        .variable_counter_mana().is_some());
                return self
                    .mana_moves_for(goal, Some(index), exact_counter_payment.then_some(action))
                    .steps
                    .iter()
                    .any(|step| {
                        (self.action(step) == *action
                            || self.variable_mana_announcement(step).as_ref() == Some(action))
                            && viable(step)
                            && emit(action.clone())
                    });
            }
            let actions = self.action_moves(goal);
            let mut proofs = legality_work::table(None, actions.len());
            let mut announced = linear::IdSet::default();
            actions.into_iter().any(|step| {
                if !*proofs[step.proof].get_or_insert_with(|| viable(&step)) {
                    return false;
                }
                if let Some(ability) = step.ability
                    && let Some(action) = self.variable_mana_announcement(&step)
                    && announced.insert((step.resource as u128) << u16::BITS | u128::from(ability))
                    && emit(action)
                {
                    return true;
                }
                emit(self.action(&step))
            })
        })
    }

    fn variable_mana_announcement(&self, step: &FundingMove) -> Option<Action> {
        let resource = &self.resources[step.resource];
        let ability = step.ability?;
        resource
            .object
            .card
            .activation(ability)
            .variable_counter_mana()?;
        Some(Action::AnnounceMana {
            card: resource.id,
            ability,
            counter_payment: Counters::default(),
            production: [0; 6],
        })
    }
    /// Test the requested activation directly. Alternative payments, costs
    /// that change other objects and renewed sources are never proposed.
    fn visit_spell_payment_moves(
        &self,
        goal: &FundingGoal,
        proposed: Option<&Action>,
        mut reachable: impl FnMut(&Self) -> bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        self.visit_distinct_actions(
            goal,
            proposed,
            |step| self.visit_applied(step, &mut reachable),
            emit,
        )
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
        let eligible = |object| self.cost_object(spec, object, source);
        // Validate the supplied prefix and extend it at most once. This
        // never trades one proposed cost object for another.
        let mut taken = legality_work::table(false, self.resource_by_id.len());
        let mut selected = prefix.to_vec();
        for &object in prefix {
            if std::mem::replace(&mut taken[object.card as usize], true) || !eligible(object) {
                return false;
            }
        }
        let mut total = prefix.iter().copied().map(weight).sum::<u128>();
        if !exact && total < u128::from(threshold) {
            for entry in &self.resources {
                let object = self.reference(entry.id);
                if !taken[object.card as usize] && eligible(object) && weight(object) != 0 {
                    total += weight(object);
                    selected.push(object);
                    if total >= u128::from(threshold) {
                        break;
                    }
                }
            }
        }
        total >= u128::from(threshold) && emit(&selected)
    }
    fn set_projected_zone_and_controller(
        controlled_permanents: &mut [usize; 2],
        object: &mut Object,
        destination: Zone,
        controller: Player,
    ) {
        if object.zone == Zone::Battlefield {
            controlled_permanents[object.controller.index()] -= 1;
        }
        if destination == Zone::Battlefield {
            controlled_permanents[controller.index()] += 1;
        }
        object.zone = destination;
        object.controller = controller;
    }

    fn refresh_designation_projection(&mut self) {
        let acquired = continuous_designations::acquisitions(self, |players| {
            std::array::from_fn(|seat| {
                players[seat]
                    && self.controlled_permanents[seat]
                        >= continuous_designations::CITYS_BLESSING_THRESHOLD
            })
        });
        for (current, acquired) in self.enduring_story.iter_mut().zip(acquired.enduring_story) {
            *current |= acquired;
        }
        for (current, acquired) in self.citys_blessing.iter_mut().zip(acquired.citys_blessing) {
            *current |= acquired;
        }
    }
    fn refresh_control_projection(&mut self) {
        self.refresh_source_bound_copies();
        for row in continuous_control::controllers(self) {
            if let Some(resource) = self
                .resources
                .get_mut(self.resource_by_id[row.object.card as usize])
                && resource.object.controller != row.controller
            {
                let zone = resource.object.zone;
                Self::set_projected_zone_and_controller(
                    &mut self.controlled_permanents,
                    &mut resource.object,
                    zone,
                    row.controller,
                );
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
            p.roles.source_linked_effects = retained.into();
        }
    }
    fn expire_projected_blighted_land(&mut self, recipient: ObjectRef) {
        if source_linked_effects::blighted_land_expired(self, recipient) {
            // Own the expired role before any later counter payment can add
            // a blight counter back to the same exact land.
            self.prepare_entry_projection();
            self.entry_projection
                .as_mut()
                .or_rollback("entry projection")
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
                .or_rollback("entry projection")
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
                &mut self
                    .entry_projection
                    .as_mut()
                    .or_rollback("entry projection")
                    .roles,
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
        linear::order(&mut self.payment_departures, |departure| {
            linear::identity(Some(departure.object))
        });
    }
    /// Only an actual battlefield departure can pay a sacrifice. Replacement
    /// changes where the object went, not why it moved or who paid.
    fn record_cost_departure(
        &mut self,
        payer: Player,
        kinds: u16,
        (food, clue): (bool, bool),
        requested: Zone,
        destination: Zone,
    ) {
        if requested == Zone::Graveyard && destination != Zone::Battlefield {
            let count = &mut self.permanents_sacrificed[payer.index()];
            *count = count
                .checked_add(1)
                .capacity("projected permanent sacrifice history exhausted");
            self.food_sacrificed[payer.index()] |= food;
            if kinds & 16 != 0 {
                self.zone_change_turn_history
                    .record_artifact_sacrifice(payer, clue);
            }
        }
        if kinds & 16 != 0 && destination == Zone::Graveyard {
            self.zone_change_turn_history
                .record_artifact_permanent_arrival();
        }
    }
    fn apply(
        &mut self,
        step: &FundingMove,
        before: &Self,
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
        let sacrifice_grant = step.sacrifices_granted_source();
        let artifact_activation = step.frozen.as_ref().map_or_else(
            || before.is_exact_artifact_permanent(before.reference(id)),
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
            let cost = cost.or_rollback("activation cost");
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
                .or_rollback("activation rules")
                .all_source_counter_payment(&step.counters, CounterAmounts::from(&counters))
                .filter(|(_, amount)| *amount != 0)
                .map(|(kind, amount)| {
                    let mut payment = step.counters.clone();
                    payment.add(kind, amount);
                    payment
                });
            let payment = automatic_payment.as_ref().unwrap_or(&step.counters);
            counters
                .pay(payment)
                .or_rollback("counter payment exceeds available counters");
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
        let tap_bonus = if pays_tap {
            let bonus = mana_tap_bonus::capture(self, self.actor, id, departure.is_some());
            self.resources[step.resource].object.tapped = true;
            bonus
        } else {
            ManaTapBonus::default()
        };
        // Tap/counter costs are real prior states, even when the departure below
        // still needs replacement planning. Do not award from a tentative raw
        // destination in the preserve-departure path.
        self.refresh_designation_projection();
        if let Some(destination) = departure {
            self.freeze_projected_entry_copy_model(id);
            if let Some(output) = &step.output
                && output.recipe.source_counter_kind().is_some()
                && !self.watched_sources.contains(&output.instance.source)
            {
                self.watched_sources.push(output.instance.source);
            }
            if preserve_departure_counters {
                let object = &mut self.resources[step.resource].object;
                let controller = object.controller;
                Self::set_projected_zone_and_controller(
                    &mut self.controlled_permanents,
                    object,
                    destination,
                    controller,
                );
            } else {
                // The fast path has already ruled out replacements. Freeze
                // the paid source before updating histories or normalizing it.
                let before = self.reference(id);
                self.remember_payment_departure(id);
                let object = &self.resources[step.resource].object;
                if object.zone == Zone::Battlefield {
                    let controller = object.controller;
                    let kinds = CharacteristicWorld::kinds(self, id);
                    let subtypes = (destination == Zone::Graveyard && kinds & 17 != 0)
                        .then(|| (self.subtypes(id), self.definition(id)));
                    let has_subtype =
                        |name| subtypes.is_some_and(|(types, card)| types.has(card, name));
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
                            self.zone_change_turn_history
                                .record_nontoken_death(controller);
                            let count = &mut self.nontoken_creatures_died;
                            *count = count
                                .checked_add(1)
                                .capacity("virtual nontoken creature death history exhausted");
                        }
                        let deaths = &mut self.controlled_creatures_died[controller.index()];
                        *deaths = deaths
                            .checked_add(1)
                            .capacity("virtual controlled death history exhausted");
                        let name = CharacteristicWorld::name(self, id);
                        self.zone_change_turn_history.death_names.record(name);
                        self.non_zombie_creature_died |= !has_subtype("Zombie");
                        self.zone_change_turn_history
                            .controlled_non_skeleton_creature_died[controller.index()] |=
                            !has_subtype("Skeleton");
                    }
                    self.record_cost_departure(
                        controller,
                        kinds,
                        (has_subtype("Food"), has_subtype("Clue")),
                        destination,
                        destination,
                    );
                }
                self.project_resource_nonbattlefield_move(step.resource, before, destination, None);
            }
        }
        // visit_applied commits source and selected additional cost components
        // in executor order, refreshing eligibility and replacement facts between them.
        if !preserve_departure_counters {
            self.refresh_control_projection();
            self.prune_source_linked_projection();
            self.refresh_designation_projection();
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
                let roles = &mut self
                    .entry_projection
                    .as_mut()
                    .or_rollback("entry projection")
                    .roles;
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
            counters
                .remove(CounterKind::Time, 1)
                .or_rollback("missing time counter");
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
            Some((_, ManaFollowup::LoseLifeEach(amount), _)) => {
                self.visit_mana_life_loss(i128::from(amount), emit)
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
            Some((source, ManaFollowup::SacrificeWithoutCounter(kind), _)) => {
                if self.reference(source.card) == source
                    && self.object(source.card).controller == self.actor
                    && self.counter_count(source.card, kind) == 0
                    && !self.sacrifice_prohibited(source.card)
                {
                    self.cost_departures(&[source], Zone::Graveyard, emit)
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
            mana_lots::add_bonus_lots(&mut self.lots, &bonus.lots);
        }
    }
    fn with_completed_tap_mana(
        &self,
        production: Mana,
        quality: Option<mana_lots::Quality>,
        output: &mana_tap_bonus::TapBonusOutput,
    ) -> Option<Self> {
        if !self.completed_mana_fits(production, output.total) {
            return None;
        }
        let mut completed = self.clone();
        completed.add_completed_mana(production, quality);
        completed.add_funding_tap_bonus(output);
        Some(completed)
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
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let mut finish = |production| {
            tap_bonus.visit_replaced_production(production, |replaced| {
                tap_bonus.visit(replaced, |bonus| {
                    if !self.completed_mana_fits(replaced, bonus.total) {
                        return false;
                    }
                    let mut next = self.clone();
                    next.add_funding_output(step, bonus, replaced);
                    next.visit_mana_followup(followup, emit)
                })
            })
        };
        if let Some(output) = &step.output {
            if let Some(split) = output.unselected_split(self, output.source_amount) {
                return self.visit_projected_mana_split(split, tap_bonus, finish);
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
        tap_bonus: &mana_tap_bonus::ManaTapReceipt,
        mut finish: impl FnMut(Mana) -> bool,
    ) -> bool {
        let Some((min, max)) = split.bounds(self.projected_mana_split_capacity(tap_bonus)) else {
            return false;
        };
        if min != max {
            auto_tap::limits::manual_only();
            return false;
        }
        finish(split.production(min))
    }
}

#[cfg(feature = "test-support")]
#[rustmage_test_access::fixture]
impl<'g> FundingState<'g> {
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
                .static_fragments()
                .chain(mana_tap_bonus::acquired_tap_mana_triggers(self, id))
                .chain(copied_triggers::tap_mana_triggers(self, id))
            {
                match *fragment {
                    LimitLandManaToOneColorless => {
                        // The original producers can be colored; the cap may make them useful
                        // for a colorless payment before the exact conditional route is tried.
                        bonus[5] = bonus[5].saturating_add(u128::from(u32::MAX));
                    }
                    ControlledBasicLandManaMultiplier(factor)
                    | ControlledTapManaMultiplier(factor)
                        if !fixed_control || self.object(id).controller == self.actor =>
                    {
                        multiplier = multiplier.saturating_mul(u128::from(factor.max(1)));
                    }
                    ControlledLandTapManaBonus(mana)
                    | ControlledLandSubtypeTapManaBonus { mana, .. }
                    | ControlledCreatureTapManaBonus(mana) => {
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
                    BasicLandTapManaBonus(amount) | LandTapManaBonus(amount) => {
                        for total in &mut bonus {
                            *total = total.saturating_add(u128::from(amount));
                        }
                    }
                    ControlledArtifactTokenTapManaBonus
                    | ControlledNonlandTapManaBonus
                    | ControlledLandProducedTypeTapManaBonus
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

    fn total_mana_upper(&self) -> u128 {
        self.mana_upper_until(u128::MAX, self.tap_mana_effects_upper(false), false)
            .0
    }

    // Count even dormant reducers. Earlier payments might change whether
    // one applies to the next conversion.
    fn possible_activation_reducer(&self) -> bool {
        self.static_sources().iter().any(|&id| {
            self.definition(id).static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::ControlledActivationReduction { .. }
                        | StaticAbilityFragment::ArtifactTokenActivationReduction(_)
                )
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
                        || object.card.static_fragments().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ChosenBasicLandType
                                    | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                            )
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
                        for fragment in provider.card.static_fragments() {
                            if let Some(production) = fragment.attachment_mana() {
                                let mut maximum = 0;
                                self.production_upper(production).visit(|mana| {
                                    maximum = maximum.max(mana.into_iter().map(u128::from).sum());
                                    false
                                });
                                total = total.saturating_add(scale_tap(maximum));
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
                    let production = self
                        .production_upper(ability.mana_production().or_rollback("mana production"));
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
                if object.card.static_fragments().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ChosenBasicLandType
                            | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                    )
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
                    for fragment in provider.card.static_fragments() {
                        if let Some(production) = fragment.attachment_mana() {
                            add(production, tap_factor);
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
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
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
}

#[cfg(feature = "test-support")]
#[rustmage_test_access::fixture]
impl<'g> FundingState<'g> {
    /// Bound each source's alternative taps once for quantity and independently
    /// for each color. A one-mana filter pays for its input out of that quantity.
    /// The bound is inconclusive for dynamic sources, entries and
    /// characteristic changes. It never removes lots or payment choices.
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
            // Entries and other projected changes invalidate this bound.
            && self.entry_projection.as_deref().is_none_or(|p| {
                !p.roles.source_linked_effects.is_empty()
                    && p.entered.is_empty()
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
            // intrinsic mana. Omit this bound for attached costs.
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
            || object.card.static_fragments().any(|fragment| {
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
                        StaticAbilityFragment::KeywordGrant(grant)
                            if grant.keywords == Keywords::HEXPROOF =>
                        {
                            false
                        }
                        // These predicates only restrict the choice of blockers.
                        // Reading power, keywords or subtypes in combat cannot
                        // change a mana source during payment.
                        StaticAbilityFragment::CannotBeBlockedIfSourcePowerAtMost(_)
                        | StaticAbilityFragment::CannotBeBlockedAfterHistoricCast
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithLessPower
                        | StaticAbilityFragment::CannotBlockAttackersWithPowerAtLeast(_)
                        | StaticAbilityFragment::CannotBlockAttackersWithPowerAtMost(_)
                        | StaticAbilityFragment::SourceCombatDeclarationTax(_)
                        | StaticAbilityFragment::AttackReturnControlledEnchantment
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtMost(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerBelow(_)
                        | StaticAbilityFragment::MustBeBlockedByEachDefenderOrNone
                        | StaticAbilityFragment::AttachedAttackerMustBeBlockedByAll
                        | StaticAbilityFragment::AttachedCannotBeBlockedByPowerAtLeast(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesWithKeyword(_)
                        | StaticAbilityFragment::CannotBeBlockedByNamelessCreatures
                        | StaticAbilityFragment::CannotBeBlockedByEnchantedOrEnchantmentCreatures
                        | StaticAbilityFragment::CannotBeBlockedByArtifactCreatures
                        | StaticAbilityFragment::CannotBeBlockedBySubtype(_)
                        | StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(_)
                        | StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(_)
                        | StaticAbilityFragment::ForbiddenBlocker(_)
                        | StaticAbilityFragment::AttachmentRule(_)
                        | StaticAbilityFragment::CanOnlyBlockOrBeBlockedBySubtype(_)
                        | StaticAbilityFragment::CanBlockOnlyFlying
                        | StaticAbilityFragment::CanBlockSubtypeAsThoughReach(_)
                        | StaticAbilityFragment::AttachedCanBlockOnlyFlying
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
                        | StaticAbilityFragment::ChosenModifier(_)
                        | StaticAbilityFragment::DynamicStats(..)
                        | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                        | StaticAbilityFragment::Changeling
                        | StaticAbilityFragment::AttachmentStats(_)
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
                        | StaticAbilityFragment::CreatureGroupBonus { .. }
                        | StaticAbilityFragment::ScalingModifier(..)
                        | StaticAbilityFragment::CreatureGroupScaling { .. }
                        | StaticAbilityFragment::CreatureGroupRecipientScaling { .. }
                        | StaticAbilityFragment::ControlledMulticoloredCreatureBonus { .. }
                        | StaticAbilityFragment::OtherControlledColorlessCreatureBonus(_)
                        | StaticAbilityFragment::AttachedUntap(_)
                        | StaticAbilityFragment::CostReduction(..)
                        | StaticAbilityFragment::Replacement(
                            _,
                            ReplacementSpec::ControlledDamageToOpponentPlusSourceCounters(_),
                        )
                        | StaticAbilityFragment::ChosenBasicLandType
                        | StaticAbilityFragment::ChosenBasicLandTypeInAddition => false,
                        StaticAbilityFragment::AttachmentManaBonus(_)
                        | StaticAbilityFragment::AttachmentMana{sacrifice:true,..} => {
                            !self.attached_to_opposing_permanent(id)
                        }
                        StaticAbilityFragment::TapMana{ condition: None, .. }
                        | StaticAbilityFragment::AttachmentMana{..} => false,
                        _ => true,
                    }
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
                ManaProduction::Choice { mask, amount } => (mask, u64::from(amount)),
                ManaProduction::Combination { mask, amount } => (mask, amount),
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
        for (id, _) in self.game().state.objects.iter().enumerate() {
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
                    // Count restricted grants too. A concrete allocation
                    // checks the recipient's tag and payment purpose.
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
                    | ManaProduction::GraveyardCardColors
                    | ManaProduction::ControlledLandManaTypes { .. }
                    | ManaProduction::LandManaColors { .. }
                    | ManaProduction::BasicLandManaColors
                    | ManaProduction::ChosenColor(_)
                    | ManaProduction::CommanderIdentity
                    | ManaProduction::TapLegendaryPermanentColor
                    | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor => {
                        recipe.in_world(self, id)
                    }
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
                    || !ability_world::CharacteristicWorld::printed_mana_abilities_available(
                        self, id,
                    )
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
            // A restricted lot may pay for a conversion. Skip this bound
            // for such lots, changing sources and contributions.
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
                    card.static_fragments().any(|fragment| {
                        (matches!(self.purpose, mana_lots::Purpose::Spell(_))
                            && cast_origins::is_cast_origin_effect(fragment))
                            || cast_origins::activation_mana_flexibility(fragment)
                            || matches!(
                                fragment,
                                StaticAbilityFragment::ChosenBasicLandType
                                    | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                                    | StaticAbilityFragment::ControlledLandsAllBasicTypes
                                    | StaticAbilityFragment::AttachedLandAllBasicTypes
                                    | StaticAbilityFragment::AllLandsGainBasicType(_)
                                    | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                                    | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                                    | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                                    | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                                    | StaticAbilityFragment::AttachmentMana { .. }
                                    | StaticAbilityFragment::AttachmentManaActivation(_)
                                    | StaticAbilityFragment::TapMana { .. }
                            )
                            || fragment.controlled_subtype_mana_template(card, true).is_some()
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
                // A layer-three substitution can change the land's intrinsic
                // mana ability without adding a layer-four type setter.
                if object.text_changes.changes_lands() {
                    return true;
                }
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
                    ManaProduction::Choice { mask, amount } => {
                        let total = &mut flexible[usize::from(mask & required_mask)];
                        *total = total.saturating_add(u128::from(amount));
                    }
                    ManaProduction::Combination { mask, amount } => {
                        let total = &mut flexible[usize::from(mask & required_mask)];
                        *total = total.saturating_add(u128::from(amount));
                    }
                    _ => return true,
                }
            }
        }
        (linked_planner().joint_colors_possible)(goal.required, required_mask, fixed, &flexible)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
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
}

#[cfg(feature = "test-support")]
#[rustmage_test_access::fixture]
impl<'g> FundingState<'g> {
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
        // absent from the current readiness bounds. Skip this test then.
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
                                || ability.variable_counter_mana().is_some()
                                || matches!(
                                    ability.mana_followup(),
                                    Some(
                                        ManaFollowup::Place { amount: 1.., .. }
                                            | ManaFollowup::SacrificeWithoutCounter(_)
                                            | ManaFollowup::DamageController(_)
                                            | ManaFollowup::LoseLifeEach(_)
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
        if matches!(self.purpose, mana_lots::Purpose::Spell(spell) if delve::potential(self, spell.card))
        {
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
                    self.object(id)
                        .card
                        .static_fragments()
                        .any(cast_origins::is_cast_origin_effect)
                }))
        {
            return true;
        }
        if goal.required[..5] != [0; 5]
            && (cast_origins::spends_mana_as_any_color(self, goal.actor)
                || (matches!(self.purpose, mana_lots::Purpose::Activation(_))
                    && self.static_sources().iter().any(|&id| {
                        self.object(id)
                            .card
                            .static_fragments()
                            .any(cast_origins::activation_mana_flexibility)
                    })))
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
                    && source.card.static_fragments().any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::TapMana {
                                condition: Some(_),
                                ..
                            } | StaticAbilityFragment::TapMana {
                                recipients:
                                    crate::cards::ManaRecipients::ControlledCreaturesWithCounter(_),
                                ..
                            }
                        )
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
                    || !self.guard_available(
                        ability.guard,
                        resource.id,
                        goal.actor,
                        if let Some(descriptor) = borrowed {
                            descriptor.words
                        } else if let Some(grant) = template {
                            self.object(grant.source.card).text_changes
                        } else if self_grant.is_some() {
                            TextChanges::default()
                        } else {
                            object.text_changes
                        },
                    )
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
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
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
        proposed: Option<&Action>,
        emit: impl FnMut([u64; 6]) -> bool,
    ) -> bool {
        let purpose = self.payment_purpose(goal);
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        let pool = mana_lots::available(self.mana, &self.lots, purpose);
        let supply = payment_symbols::Supply::eligible(pool, &self.lots, purpose);
        let mut emit = emit;
        let cost =
            payment_symbols::Cost::adjusted(goal.required, adjusted, goal.snow_cost(), false);
        if let Some(action) = proposed {
            let payment = match *action {
                Action::PayFaceUp { payment }
                | Action::PayRoomUnlock { payment }
                | Action::PayPlot { payment }
                | Action::PayForetell { payment }
                | Action::PaySuspend { payment }
                | Action::PayCompanion { payment }
                | Action::PayResolutionMana { payment }
                | Action::PayAttackCost { payment }
                | Action::PayBlockCost { payment } => payment,
                _ => return false,
            };
            if (0..6).any(|i| u128::from(payment[i]) > pool[i] || payment[i] < adjusted.required[i])
                || (0..6)
                    .map(|i| u64::from(payment[i] - adjusted.required[i]))
                    .sum::<u64>()
                    != adjusted.generic
            {
                return false;
            }
            let paid = payment.map(u64::from);
            return supply.as_ref().is_none_or(|s| s.accepts(cost, paid)) && emit(paid);
        }
        if let Some(supply) = supply {
            auto_tap::limits::manual_only();
            return supply.visit_allocations(cost, |payment| emit(payment.map(u64::from)));
        }
        visit_funding_payments(pool, adjusted.required, adjusted.generic, emit)
    }

    pub(super) fn live_mana_purpose(&self) -> mana_lots::Purpose {
        self.purpose.with_live_characteristics(self, self.actor)
    }
    /// Final-purpose facts follow the speculative world, including subtype grants
    /// lost or gained while mana abilities are activated.
    fn payment_purpose(&self, goal: &FundingGoal) -> mana_lots::Purpose {
        self.projected_purpose(goal).with_required(goal.required)
    }

    /// Only lots eligible for the enclosing payment can reduce a colored
    /// deficit. Use the same witness before and after paying the source cost.
    pub(super) fn preferred_mana_allocation(
        &self,
        goal: &FundingGoal,
        receipt: &mana_tap_bonus::ManaTapReceipt,
    ) -> Mana {
        let pool = mana_lots::available(self.mana, &self.lots, self.payment_purpose(goal));
        std::array::from_fn(|i| {
            receipt.unreplaced_required(u128::from(goal.required[i]).saturating_sub(pool[i])) as u32
        })
    }

    fn projected_purpose(&self, goal: &FundingGoal) -> mana_lots::Purpose {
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
    fn reachable(&self, goal: &FundingGoal) -> bool {
        self.reachable_with_evidence(goal, None)
    }
    fn reachable_with_evidence(&self, goal: &FundingGoal, evidence: Option<u64>) -> bool {
        self.reachable_with_completion(goal, evidence, None, &mut |world| world.cost_completion())
    }
    fn reachable_with_completion(
        &self,
        goal: &FundingGoal,
        evidence: Option<u64>,
        modes: Option<&OnceCell<Vec<FundingMove>>>,
        completion: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        legality_work::charge(self.resources.len().saturating_add(self.lots.len()));
        ability_evaluation::during_visit(self, || {
            (linked_planner().reachable)(planner::Search {
                modes,
                world: self,
                goal,
                evidence,
                completion,
            })
        })
    }
}

#[cfg(feature = "test-support")]
#[rustmage_test_access::fixture]
impl<'g> FundingState<'g> {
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
    // both be paid from one inventory. This bound does not cover ordered
    // costs, nonmana contributions or changing sources.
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
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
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
                ability: step.ability.or_rollback("grant template slot"),
                production: step.production,
            };
        }
        if let Some(grantor) = step.grantor {
            // The synthetic grant slot is carried by the output key.
            // It is not a printed activation on the receiving card.
            if step.ability.is_some() || step.mana_activation_life_increase != 0 {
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
                ability: step.ability.or_rollback("external mana ability"),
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
        legality_work::relation_reads(1);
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
        state.cost_group = Some((spec, group.into()));
        state.reachable(&goal)
    }
    pub(super) fn stationary_discard_spell_ceiling(&self, a: &Announcement) -> Option<u32> {
        let source = a.item.source?;
        let spec = source.card.additional_cost()?;
        if spec.kind != EffectChoiceKind::DiscardXCards(None) || spec.filter != SacrificeFilter::ANY
        {
            return None;
        }
        let goal = self.funding_goal(a);
        let world = FundingState::from_game(self, &goal);
        // Ordinary independent mana taps neither add to the hand nor consume
        // a card as a cost. Other routes keep exact projected funding.
        if !world.fixed_payment_inventory(FundingState::only_tap_mana) {
            return None;
        }
        let count = self
            .state
            .objects
            .rows()
            .enumerate()
            .filter(|(id, object)| {
                *id != source.id as usize
                    && object.zone == Zone::Hand
                    && object.owner == a.item.controller
                    && object.is_card()
            })
            .count();
        Some(u32::try_from(count).unwrap_or(u32::MAX))
    }

    fn stationary_creature_materials(&self, a: &Announcement, filter: SacrificeFilter) -> bool {
        if (filter != SacrificeFilter::CREATURE && filter != SacrificeFilter::OTHER_CREATURE)
            || legality_work::rows(&self.state.static_sources).iter().any(|&id| {
                // Cast limits qualify the announcement. They do not change
                // creature membership or the mana inventory during payment.
                ability_world::CharacteristicWorld::definition(self, id)
                    .static_fragments()
                    .any(|fragment| !matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::SpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::NoncreatureSpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::ControllerOwnTurnSpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::SpellCastLimitExceptCreatureType { .. }
                    ))
            })
        {
            return false;
        }
        let goal = self.funding_goal(a);
        let world = FundingState::from_game(self, &goal);
        // The ordinary tap observers only enqueue stack abilities. They do
        // not alter the cohort during the mana window.
        world.fixed_payment_inventory(FundingState::only_tap_mana)
    }

    pub(super) fn stationary_sacrifice_count_ceiling(&self, a: &Announcement) -> Option<u32> {
        let source = a.item.source?;
        let filter = a.sacrifice_count_x_filter()?;
        if !self.stationary_creature_materials(a, filter) {
            return None;
        }
        let query = self.characteristic_query();
        let actor = a.item.controller;
        let count = self
            .state
            .objects
            .rows()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && (!filter.other || *id != source.id as usize)
                    && object.controller == actor
                    && query.kinds(*id as CardId) & crate::cards::CREATURE_KIND != 0
            })
            .count();
        Some(u32::try_from(count).unwrap_or(u32::MAX))
    }

    /// A common payment witness covers every donor only when sacrificing any
    /// eligible creature leaves the stationary mana inventory untouched.
    pub(super) fn sacrifice_count_group_preserves_mana(
        &self,
        a: &Announcement,
        filter: SacrificeFilter,
    ) -> bool {
        if !self.stationary_creature_materials(a, filter) {
            return false;
        }
        let query = self.characteristic_query();
        self.state.objects.rows().enumerate().all(|(id, object)| {
            if object.zone != Zone::Battlefield || object.controller != a.item.controller {
                return true;
            }
            let kinds = query.kinds(id as CardId);
            kinds & crate::cards::CREATURE_KIND == 0
                || (kinds & crate::cards::LAND_KIND == 0
                    && object
                        .card
                        .activations()
                        .iter()
                        .all(|ability| ability.mana_production().is_none())
                    && ability_world::CharacteristicWorld::granted_mana(self, id as CardId)
                        .is_empty())
        })
    }

    pub(super) fn can_fund_sacrifice_group(
        &self,
        goal: FundingGoal,
        _spec: AdditionalCost,
        group: &[ObjectRef],
    ) -> bool {
        let mut state = FundingState::from_game(self, &goal);
        state.sacrifice_group = group.into();
        state.reachable(&goal)
    }
    pub(super) fn can_fund(&self, goal: FundingGoal) -> bool {
        let purpose = self.funding_purpose(&goal);
        self.can_fund_for(goal, purpose)
    }
    pub(super) fn can_fund_face_up(
        &self,
        goal: FundingGoal,
        object: ObjectRef,
        method: manifest::FaceUpMethod,
    ) -> bool {
        let mut state = FundingState::from_game(self, &goal);
        state.set_purpose(mana_lots::Purpose::face_up(self, object, method));
        state.required_face_up = Some(object);
        state.reachable(&goal)
    }
    /// For ordinary crew and saddle the funding world is identical for
    /// every candidate. Compute eligible power and the chosen total once.
    /// A cost with a separate mana component still checks the exact prefix.
    pub(super) fn visit_contributors(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let goal = self.funding_goal(a);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(self.purpose_for_item(&a.item));
        let Some(choice) = world.contributors.as_ref() else {
            return false;
        };
        let ordinary = goal.nonmana_activation() && a.generic_cost_increase == 0;
        if ordinary
            && !(goal.activation_life_payable(&world)
                && world.obligations(&goal)
                && world.reserved_costs_payable(&goal))
        {
            return false;
        }
        let mut options = Vec::new();
        let Some((paid, maximum)) = choice.powers(&world, |object, base, bonus, positive| {
            let action = if choice.saddle {
                Action::ChooseSaddler { object }
            } else {
                Action::ChooseCrewer { object }
            };
            if proposed.is_none_or(|a| *a == action) {
                options.push((action, object, base, bonus, positive));
            }
        }) else {
            return false;
        };
        for (action, object, base, bonus, positive) in options {
            let payable = if ordinary {
                let mut power = maximum;
                if !positive {
                    power.add(base);
                    power.add(bonus);
                }
                power.enough(choice.minimum)
            } else {
                legality_work::charge(choice.selected.len());
                let mut selected = choice.selected.clone();
                selected.push(object);
                self.contributor_selection_fundable(&selected, false)
            };
            if payable && emit(action) {
                return true;
            }
        }
        let finish = if choice.saddle {
            Action::FinishSaddle
        } else {
            Action::FinishCrew
        };
        if proposed.is_none_or(|a| *a == finish)
            && (if ordinary {
                paid.enough(choice.minimum)
            } else {
                self.contributor_selection_fundable(&choice.selected, true)
            })
            && emit(finish)
        {
            return true;
        }
        if choice.loyalty != crew::LoyaltyCrewCost::Available || !choice.selected.is_empty() {
            return false;
        }
        // Use the shared projection for a cost with no separate mana. The
        // chosen walker changes only which exact counter must still be payable.
        (0..self.state.objects.len()).any(|id| {
            let walker = self.object_ref(id as CardId);
            let action = Action::ChooseAdditionalCost { object: walker };
            proposed.is_none_or(|proposed| *proposed == action)
                && crew::can_remove_crew_loyalty(self, choice.actor, walker)
                && if ordinary {
                    crew::can_remove_crew_loyalty(&world, choice.actor, walker)
                } else {
                    self.crew_loyalty_fundable(walker)
                }
                && emit(action)
        })
    }
    pub(super) fn contributor_selection_fundable(
        &self,
        selected: &[ObjectRef],
        complete: bool,
    ) -> bool {
        self.contributor_payment_fundable(selected, complete, None)
    }

    pub(super) fn crew_loyalty_fundable(&self, walker: ObjectRef) -> bool {
        self.contributor_payment_fundable(&[], true, Some(walker))
    }

    fn contributor_payment_fundable(
        &self,
        selected: &[ObjectRef],
        complete: bool,
        loyalty: Option<ObjectRef>,
    ) -> bool {
        let a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        };
        let goal = self.funding_goal(a);
        let mut world = FundingState::from_game(self, &goal);
        let selection = match world.contributors.as_mut() {
            Some(value) => value,
            None => return false,
        };
        selection.selected = selected.into();
        selection.complete = complete;
        if let Some(walker) = loyalty {
            selection.loyalty = crew::LoyaltyCrewCost::Selected(walker);
        }
        world.set_purpose(self.purpose_for_item(&a.item));
        if goal.nonmana_activation() && a.generic_cost_increase == 0 {
            return world.nonmana_obligations_payable(&goal);
        }
        world.reachable(&goal)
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

    /// A fresh priority visit shares one conservative producer inventory.
    /// Never use this proof for a projected payment or a material cost.
    pub(super) fn no_activation_mana(
        &self,
        actor: Player,
        source: ObjectRef,
        ability: &ActivatedAbility,
    ) -> bool {
        self.state.pending == Pending::Priority
            && self.state.priority == actor
            && self.state.announcing.is_none()
            && self.state.mana_announcement_stack.is_none()
            && self.state.players[actor.index()].mana == [0; 6]
            && self.mana_lots(actor).is_empty()
            && !auto_tap::limits::active()
            && match ability.source_zone() {
                Zone::Battlefield => self.on_battlefield(source.card),
                Zone::Graveyard if *ability == ActivatedAbility::GRANTED_SCAVENGE => {
                    let object = &self.state.objects[source.card as usize];
                    object.zone == Zone::Graveyard && object.owner == actor && object.is_card()
                }
                _ => false,
            }
            && self.object_ref(source.card) == source
            && ability.mana_production().is_none()
            && ability.cost.additional.is_none()
            && waterbend::TapPayment::for_activation(ability, source, None).is_none()
            && ability_evaluation::priority_sources(self).is_some_and(|inventory| {
                *inventory
                    .no_mana_producers
                    .get_or_init(|| sources::no_mana_producers(self))
            })
    }

    /// Ordinary generic reductions cannot pay a required mana symbol.
    /// Check every printed alternative and leave replacements and symbol
    /// reductions to the target-aware and payment-specific visitors.
    pub(super) fn unfunded_printed_activation(
        &self,
        actor: Player,
        card: CardId,
        definition: Card,
        index: u16,
        ability: &ActivatedAbility,
    ) -> bool {
        ability.cost.colored != [0; 6]
            && !ability.is_equip()
            && !ability.cycling
            && !ability.has_phyrexian_activation_cost()
            && !definition.power_up_abilities().contains(&index)
            && ability
                .cost
                .mana_options()
                .all(|cost| cost.colored != [0; 6])
            && self.no_activation_mana(actor, self.object_ref(card), ability)
    }

    fn unfunded_priority_activation(
        &self,
        goal: &FundingGoal,
        purpose: mana_lots::Purpose,
    ) -> bool {
        let Some((source, index, _, definition, None, ActivationCostRoute::Printed)) =
            goal.source.as_ref()
        else {
            return false;
        };
        matches!(purpose, mana_lots::Purpose::Activation(_))
            && goal.reserve.is_none()
            && goal.requires_mana()
            && self.no_activation_mana(goal.actor, *source, definition.activation(*index))
    }

    pub(super) fn can_fund_for(&self, goal: FundingGoal, purpose: mana_lots::Purpose) -> bool {
        let purpose = purpose.with_required(goal.required);
        if let mana_lots::Purpose::Spell(spell) = purpose
            && legality_work::rows(self.prohibited_cast_values(goal.actor))
                .contains(&spell.mana_value)
        {
            return false;
        }
        if self.contributor_requirement(&goal).is_some() {
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(purpose);
            if goal.nonmana_activation()
                && goal.source.as_ref().is_some_and(|(source, ..)| {
                    self.named_activation_generic_increase(source.card) == 0
                })
            {
                return world.nonmana_obligations_payable(&goal);
            }
            return world.reachable(&goal);
        }
        if self.state.announcing.as_ref().is_some_and(|a| {
            a.cast_costs.is_some()
                || a.additional_cost()
                    .is_some_and(|s| s.kind.variable_cost_minimum().is_some())
        }) {
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(purpose);
            return world.reachable(&goal);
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
            let Some(spec) = a.additional_cost() else {
                return false;
            };
            if !group.iter().all(|&r| {
                self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    a.item
                        .source
                        .or_rollback("cost announcement has object source")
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
        if !reserve_obligations(
            self,
            &goal,
            reserve,
            |source| self.announced_cost_words(source),
            |card| self.keywords(card),
        ) || !source_obligations(
            self,
            &goal,
            object,
            goal.source
                .as_ref()
                .map_or(CounterAmounts::default(), |(r, ..)| {
                    self.counter_amounts(r.card)
                }),
            object.map_or(0, |o| {
                self.object_kinds(goal.source.as_ref().or_rollback("object source").0.card, o)
            }),
            self.state.players[goal.actor.index()].life,
            self.mana_activation_life_increase_for_goal(&goal),
            self.exhaust_reuse_authorized_for_goal(&goal),
            self.self_granted_goal(&goal),
            goal.source_tap_committed(self),
        ) {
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
            && goal.reserved_object_payable(self)
        {
            return true;
        }
        if goal.nonmana_activation()
            && (!goal.activation_life_payable(self)
                || !goal.source_sacrifice_payable(self)
                || !goal.reserved_object_payable(self))
        {
            return false;
        }
        if self.unfunded_priority_activation(&goal, purpose) {
            return false;
        }
        let mut state = FundingState::from_game(self, &goal);
        // A purpose such as delve can append graveyard resources. Cached
        // moves refer to slots in the original resource list.
        let resource_count = state.resources.len();
        state.set_purpose(purpose);
        // Only the fresh projection can use the priority menu's inventory.
        // A reserved battlefield object is already in the resource layout.
        let sources = if self.state.pending == Pending::Priority
            && self.state.priority == goal.actor
            && self.state.announcing.is_none()
            && !auto_tap::limits::active()
            && state.entry_projection.is_none()
            && state.hidden_library_tops == 0
            && state.contributors.is_none()
            && state.resources.len() == resource_count
            && match &goal.source {
                None => goal.reserve.is_none(),
                Some((_, index, _, definition, ..)) => {
                    let ability = definition.activation(*index);
                    // A possible producer must still exclude its own active
                    // instance. Paid filters cannot occur in the ordinary list.
                    object.is_some_and(|o| o.zone == Zone::Battlefield)
                        && !ordinary_mana::activation(*definition, *index, ability)
                        && if state.fits_source_window() {
                            goal.reserve.is_none()
                                || reserve.is_some_and(|o| o.zone == Zone::Battlefield)
                        } else {
                            !ability.cost.tap
                                && goal.reserve.is_none()
                                && state.artifact_activated[goal.actor.index()]
                                    == self.artifact_activated_this_turn(goal.actor)
                        }
                }
            } {
            ability_evaluation::priority_sources(self)
        } else {
            None
        };
        let modes = sources.as_ref().map(|cache| {
            if goal.source.is_some() && !state.fits_source_window() {
                &cache.wide_activations
            } else {
                &cache.by_artifact_history
                    [usize::from(state.artifact_activated[goal.actor.index()])]
            }
        });
        state.reachable_with_completion(&goal, None, modes, &mut |world| world.cost_completion())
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
        let purpose = purpose.with_required(goal.required);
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
                        convoke::spell_available(self, goal.actor, &spell)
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
        state.reachable(&goal)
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
        .unwrap_or(false)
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
        let additional = a.additional_cost();
        // A declared material count has its own ordered clause. Mana can
        // be paid while the player's exact material choices are still open.
        let material_after_mana = matches!(self.state.pending, Pending::PayCosts { .. })
            && (a.exact_cast_material_group().is_some()
                || a.sacrifice_count_x_filter().is_some()
                    && additional.is_some_and(|spec| {
                        matches!(spec.kind, EffectChoiceKind::SacrificePermanents(_))
                    }))
            && a.cast_costs.as_ref().is_some_and(|costs| {
                !costs.mana_paid
                    && (!costs.mana_closed || costs.active_clause() == Some(CastCostClause::Mana))
            });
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
            || additional.is_some_and(forage::is_forage_cost) && a.forage.is_none()
            || a.needs_mana_cost()
            || a.activation_order_costs().is_some()
            || a.spell_order_costs.is_some()
            || ((a.item.source?.card.tiered_costs().is_some()
                || a.item.source?.card.modal_material_cost().is_some())
                && a.item.mode.is_none())
            || (additional.is_some_and(|spec| {
                !forage::is_forage_cost(spec)
                    && evidence::threshold(spec).is_none()
                    && !matches!(
                        spec.kind,
                        EffectChoiceKind::UntapCreatures(_) | EffectChoiceKind::ProcessExiled
                    )
            }) && !material_after_mana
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
        if delve::item_potential(self, &a.item) {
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
        world.reachable(&goal)
    }
    pub(super) fn blight_x_cost_fundable(&self, a: &Announcement, cost: ManaCost, x: u32) -> bool {
        let mut proposal = a.clone();
        proposal.item.x = Some(x);
        if !self.chosen_cast_value_allowed(&proposal.item) {
            return false;
        }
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
        world.reachable(&goal)
    }
    pub(super) fn cost_discount_intervals(&self, a: &Announcement) -> Vec<XInterval> {
        let mut intervals: Vec<XInterval> = Vec::new();
        for count in 0..=self.cost_discount_limit(
            a.printed_additional_cost()
                .or_rollback("discount cost")
                .kind,
            a.item.controller,
            a.item.source.or_rollback("spell source").id,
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
        let Some(source) = proposal.item.source else {
            return false;
        };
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
        world.reachable(&goal)
    }

    pub(super) fn announcement_cost_fundable(&self, a: &Announcement, cost: ManaCost) -> bool {
        self.spell_routes(a, cost, &|route| {
            self.price_kicked_announcement(route, cost)
        })
    }
    /// A scalar probe has already fixed X. It may choose a printed price
    /// and kicker, but cannot re-enter the interval builder.
    pub(super) fn announced_x_fundable(&self, a: &Announcement, cost: ManaCost) -> bool {
        let Some(x) = a.item.x else {
            return false;
        };
        self.spell_routes(a, cost, &|route| {
            route.kicker_x_minimum().is_none_or(|minimum| x >= minimum)
                && self.price_chosen_announcement(route, cost)
        })
    }
    fn spell_routes(
        &self,
        a: &Announcement,
        cost: ManaCost,
        price: &dyn Fn(&Announcement) -> bool,
    ) -> bool {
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
                amount == cost
                    && self
                        .selected_spell_route(a, index)
                        .is_some_and(|proposal| self.price_spell_route(&proposal, price))
            });
        }
        self.price_spell_route(a, price)
    }

    fn price_spell_route(&self, a: &Announcement, price: &dyn Fn(&Announcement) -> bool) -> bool {
        if a.needs_kicker() {
            let card = match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .card;
            return card.kicker_selections().any(|slots| {
                self.kicker_proposal(a, slots)
                    .is_some_and(|proposal| price(&proposal))
            });
        }
        price(a)
    }
    fn price_kicked_announcement(&self, a: &Announcement, cost: ManaCost) -> bool {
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
                if self.price_chosen_announcement(&probe, cost) {
                    return true;
                }
                let Some(source) = a.item.source else {
                    return false;
                };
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
        self.price_chosen_announcement(a, cost)
    }
    fn price_chosen_announcement(&self, a: &Announcement, cost: ManaCost) -> bool {
        self.chosen_cast_value_allowed(&a.item)
            && self
                .defiler_completion_fundable(a, cost)
                .unwrap_or_else(|| self.price_after_defilers(a, cost))
    }

    pub(super) fn price_after_defilers(&self, a: &Announcement, cost: ManaCost) -> bool {
        if a.item.kind == StackKind::Spell
            && (a.cost_discount_count().is_some()
                || a.printed_additional_cost()
                    .is_some_and(|spec| spec.kind.generic_reduction_per_card().is_some()))
        {
            return a.cost_discount_count().map_or_else(
                || {
                    (0..=self.cost_discount_limit(
                        a.printed_additional_cost()
                            .or_rollback("discount cost")
                            .kind,
                        a.item.controller,
                        a.item.source.or_rollback("spell source").id,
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
            return [false, true].into_iter().any(|pay| {
                if !pay && a.behold_required {
                    return false;
                }
                let mut proposal = a.clone();
                proposal
                    .item
                    .cast
                    .as_mut()
                    .or_rollback("cast receipt")
                    .beheld = Some(pay);
                proposal.cost = None;
                proposal.initialize_cast_costs(convoke::item_cost_potential(self, &proposal.item));
                proposal
                    .cost_options()
                    .any(|c| self.price_after_behold(&proposal, c))
            });
        }
        self.price_after_behold(a, cost)
    }

    fn price_after_behold(&self, a: &Announcement, cost: ManaCost) -> bool {
        if a.needs_waterbend_cost() {
            return [false, true].into_iter().any(|pay| {
                let mut proposal = a.clone();
                proposal
                    .item
                    .cast
                    .as_mut()
                    .or_rollback("cast record")
                    .waterbend = Some(pay);
                proposal
                    .cost_options()
                    .any(|c| self.price_after_waterbend(&proposal, c))
            });
        }
        self.price_after_waterbend(a, cost)
    }

    fn price_after_waterbend(&self, a: &Announcement, cost: ManaCost) -> bool {
        let Some(cost_source) = a.item.source else {
            return false;
        };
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
                    cost_source.card.activation(ability).program.first(),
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
        if a.selected_modal_material().is_some() {
            return self.behold_announcement_fundable(a, cost);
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
            && cost_source.card.activation(ability).life_x_cost()
        {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            proposal.add_life_cost(a.item.x.unwrap_or(0));
            proposal.initialize_cast_costs(false);
            return self.activation_packet_fundable(&proposal);
        }
        if matches!(
            a.limited_cast_permission.as_deref(),
            Some(
                LimitedCastPermission::LinkedExilePaid(_) | LimitedCastPermission::PaidGraveyard(_)
            )
        ) {
            let source = cost_source;
            return (match a.item.cast {
                Some(value) => value,
                None => return false,
            }
            .method
                != CastMethod::Normal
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
            let source = cost_source;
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
                let source = match proposal.item.source {
                    Some(value) => value,
                    None => return false,
                };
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
        // The contributor is chosen after X. Keep that choice available
        // even when the spell has already declared an additional life cost.
        if a.item.cast.is_some_and(|c| c.method.is_harmonize()) {
            let mut selected = a.clone();
            selected.cost = Some(cost);
            if let Some(object) = selected.harmonizer {
                return self.harmonize_choice_fundable(&selected, object);
            }
            return self.any_harmonizer_fundable(&selected);
        }
        if a.has_ordered_life_cost()
            || a.has_ordered_origin_payment()
            || a.resolution_cast_x_symbols > 0
            || a.resolution_madness_card.is_some()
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
        if a.item.kind == StackKind::Spell && cost_source.card.behold_cast().is_some() {
            return self.behold_announcement_fundable(a, cost);
        }
        if let StackKind::ActivatedAbility { ability } = a.item.kind
            && (Self::activation_target_sensitive(cost_source.card, ability)
                || self.item_has_equipment_activation_target_discount(&a.item)
                || self.item_has_activation_subtype_target_tax(&a.item))
        {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            return self.announcement_activation_target_fundable(&proposal, None, false);
        }
        if a.item.kind == StackKind::Spell && cost_source.card.has_target_cost_modifier() {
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
                    .map_or(&[], |rows| rows.as_slice()),
            );
        }
        if a.item
            .cast
            .is_some_and(|c| c.method == CastMethod::Flashback)
            && let Some(spec) = cost_source.card.flashback_additional()
        {
            let Some(cost) = self.reduced_spell_cost(a.item.controller, cost_source.id, cost)
            else {
                return false;
            };
            if let EffectChoiceKind::PayLife(amount) = spec.kind {
                let life = i128::from(amount);
                if self.state.players[a.item.controller.index()].life < life
                    || !life_loss::cost_payment_allowed(
                        self,
                        life_loss::CostKind::item(&a.item),
                        life,
                    )
                {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.total_cost = Some(cost);
                return self.additional_life_route_fundable(&proposal);
            }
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
                    | EffectChoiceKind::SacrificePermanents(_)
                    | EffectChoiceKind::ReturnSnowLands(_)
                    | EffectChoiceKind::ReturnBasicLands(_)
                    | EffectChoiceKind::ReturnLands(_)
                    | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                    | EffectChoiceKind::ExileGraveyardCards(_)
                    | EffectChoiceKind::ExileHandCardsOfColor { .. }
                    | EffectChoiceKind::DiscardCards(_)
                    | EffectChoiceKind::DiscardXCards(Some(_))
                    | EffectChoiceKind::ExileGraveyardSymbols { .. }
            ) {
                return self.group_cost_fundable(goal, purpose, spec, cost_source.object, &[]);
            }
            return self.state.objects.iter().enumerate().any(|(id, _)| {
                let candidate = self.object_ref(id as CardId);
                self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    cost_source.object,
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
            let Some(cost) = self.reduced_spell_cost(a.item.controller, cost_source.id, cost)
            else {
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
                Self::creature_counter_spec(match a.graveyard_origin_counter_cost() {
                    Some(value) => value,
                    None => return false,
                }),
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
            let definition = cost_source.card;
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
                        cost_source.id,
                        base,
                        a.additional,
                    ),
                    Some(false) => {
                        self.bargain_cost_fundable(a.item.controller, cost_source.id, base, None)
                    }
                    None => self.initial_bargain_fundable(a.item.controller, cost_source.id, base),
                };
            }
            if definition.collect_evidence_cost().is_some() {
                return match a.item.cast.and_then(|c| c.evidence) {
                    Some(collect) => self.evidence_cast_fundable(
                        a.item.controller,
                        cost_source.id,
                        base,
                        collect,
                    ),
                    None => {
                        self.evidence_cast_fundable(a.item.controller, cost_source.id, base, false)
                            || self.evidence_cast_fundable(
                                a.item.controller,
                                cost_source.id,
                                base,
                                true,
                            )
                    }
                };
            }
            let Some(total) = self.spell_total_for_traits(
                a.item.controller,
                cost_source.id,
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
            return world.reachable(&goal);
        }
        if a.item.kind == StackKind::Spell
            && !self.spell_cost_option_available(a.item.controller, cost_source.id, cost)
        {
            return false;
        }
        if a.item.kind == StackKind::Spell
            && (a.payment_x_symbols() > 0 || cost_source.card.x_symbols() > 0)
        {
            return a.item.x.is_some_and(|x| {
                let mut proposal = a.clone();
                proposal.cost = Some(cost);
                let source = cost_source;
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
        if cost_source.card.has_target_cost_modifier() && a.item.kind == StackKind::Spell {
            return self.announcement_target_fundable(a, None, Some(cost), None, None, false);
        }
        if a.item.kind == StackKind::Spell && cost_source.card.collect_evidence_cost().is_some() {
            return self.evidence_cast_fundable(
                a.item.controller,
                cost_source.id,
                cost,
                a.item.cast.is_some_and(|c| c.evidence == Some(true)),
            );
        }
        if a.item.kind == StackKind::Spell && cost_source.card.has_bargain() {
            return self.bargain_cost_fundable(
                a.item.controller,
                cost_source.id,
                cost,
                a.additional,
            );
        }
        match a.item.kind {
            StackKind::Spell => self.spell_can_fund_for_purpose(
                a.item.controller,
                cost_source.id,
                Self::with_kicker_cost(
                    Self::with_offspring_cost(
                        cost,
                        cost_source.card,
                        a.item.cast.is_some_and(|c| c.offspring == Some(true)),
                    ),
                    cost_source.card,
                    a.item.cast.as_ref(),
                ),
                cost_source.card,
                self.purpose_for_item(&a.item),
            ),
            StackKind::ActivatedAbility { .. }
                if a.item.borrowed_slot.is_some() && a.additional_cost().is_some() =>
            {
                let mut proposal = a.clone();
                proposal.total_cost = Some(cost);
                self.activation_packet_fundable(&proposal)
            }
            StackKind::ActivatedAbility { ability } => self.activation_can_fund(
                FundingGoal {
                    reserve: None,
                    actor: a.item.controller,
                    required: cost.colored,
                    generic: cost.generic,
                    source: Some((
                        cost_source.object,
                        ability,
                        a.counter_payment.clone(),
                        cost_source.card,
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
            | StackKind::GrantedMadness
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
                .or_rollback("selected equip route");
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
                                .or_rollback("cost announcement has object source")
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
                                        .or_rollback("cost announcement has object source")
                                        .id,
                                    Self::announcement_base_cost(announcement),
                                    announcement.item.x.unwrap_or(0),
                                )
                                .or_rollback("validated scalar cost");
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
                        announcement
                            .cost_options()
                            .next()
                            .or_rollback("activation cost")
                    });
                FundingGoal {
                    reserve: self.announcement_reserve(announcement),
                    actor: announcement.item.controller,
                    required: cost.colored,
                    generic: cost.generic,
                    // Once ordered payment starts, the remaining mill packet
                    // checks life and the exact sacrifice itself. Rechecking
                    // the printed source would demand already-paid costs.
                    source: (!(announcement.ordered_craft() && announcement.craft_source_paid()
                        || announcement.ordered_mill()
                            && announcement
                                .cast_costs
                                .as_ref()
                                .is_some_and(|c| c.mana_closed)))
                    .then_some((
                        announcement
                            .item
                            .source
                            .or_rollback("cost announcement has object source")
                            .object,
                        ability,
                        announcement.counter_payment.clone(),
                        announcement
                            .item
                            .source
                            .or_rollback("cost announcement has object source")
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
            | StackKind::GrantedMadness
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
        self.choice_hint(|| self.read_mana_payment_domain())
    }
    fn read_mana_payment_domain(&self) -> Option<ManaPaymentDomain> {
        if matches!(
            self.state.pending,
            Pending::AttackPayment { .. } | Pending::BlockPayment { .. }
        ) {
            let request = self.state.combat_payment.as_ref()?;
            if request.generic == 0 && request.return_enchantments != 0 {
                return None;
            }
            let mut available = self.available_mana(request.player, mana_lots::Purpose::Other);
            for lot in self.mana_lots(request.player) {
                if lot.quality.restriction == ManaRestrictionView::Nongeneric {
                    for (amount, held) in available.iter_mut().zip(lot.amounts) {
                        *amount -= u32::try_from(held).ok()?;
                    }
                }
            }
            return (self.combat_costs_payable_in(self, request.player, &mut false)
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
        let goal = self.funding_goal(a);
        let purpose = self.purpose_for_item(&a.item).with_required(goal.required);
        let pool = self.available_mana(a.item.controller, purpose);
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
            if !state.nonmana_obligations_payable(&goal)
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
                    .map(|amount| u32::try_from(amount).capacity("subset of concrete mana pool")),
            }),
            snow_as_any_color: (required[..5] != [0; 5]
                && cast_origins::spends_snow_as_any_color(self, a.item.controller, purpose))
            .then(|| {
                mana_lots::available_snow(lots, purpose)
                    .map(|amount| u32::try_from(amount).capacity("subset of concrete mana pool"))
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
        world.reachable(&goal)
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
        world.reachable(&goal)
    }

    pub(super) fn activation_total_fundable(&self, candidate: &Announcement) -> bool {
        self.activation_packet_fundable(candidate)
    }
    /// Initial acquired nonmana activations need the immutable packet's origin
    /// before any live announcement exists. Reuse the full cost context so
    /// source use, target totals and additional witnesses stay in one world.
    pub(super) fn activation_packet_fundable(&self, candidate: &Announcement) -> bool {
        let goal = self.funding_goal(candidate);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(self.purpose_for_item(&candidate.item));
        world.set_payment_context(candidate);
        if goal.nonmana_activation() && candidate.generic_cost_increase == 0 {
            // A full proposal still has no mana-ability window when its total
            // contains only nonmana costs. Complete those costs in this world.
            return world.nonmana_obligations_payable(&goal) && world.cost_completion();
        }
        world.reachable_with_evidence(&goal, candidate.evidence.as_ref().map(|row| row.threshold))
    }
    pub(super) fn waterbend_cost_fundable(&self, announcement: &Announcement, pay: bool) -> bool {
        let mut proposal = announcement.clone();
        match proposal.item.cast.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .waterbend = Some(pay);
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
        world.reachable(&goal)
    }
    pub(super) fn mana_packet_fundable(
        &self,
        packet: &SpellView,
        counters: Counters,
        production: Mana,
    ) -> bool {
        // Only an explicit standalone activation gets to choose additional
        // costs or start a filter. A payment uses the independent modes in
        // FundingState::moves and can never create another cost frame.
        if self.state.announcing.is_some() || self.state.mana_announcement_stack.is_some() {
            return false;
        }
        if let (StackKind::ActivatedAbility { ability }, Some(source)) =
            (packet.kind, packet.source)
            && !self.packet_turn_limit_available(packet, ability, source)
        {
            return false;
        }
        let candidate = self.payment_announcement(packet.clone(), counters, Some(production), None);
        self.mana_cost_routes_fundable(candidate)
    }
    fn mana_cost_routes_fundable(&self, mut candidate: Announcement) -> bool {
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
                                selected: Default::default(),
                                skip_to: 0,
                            }));
                            self.manual_mana_fundable(&candidate)
                        })
                    } else {
                        self.manual_mana_fundable(&candidate)
                    }
                })
        })
    }
    fn manual_mana_fundable(&self, candidate: &Announcement) -> bool {
        if candidate.item.mana_activation_key().is_some_and(|key| {
            legality_work::rows(&self.active_mana_activation_keys()).contains(&key)
        }) {
            return false;
        }
        let goal = self.funding_goal(candidate);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(self.purpose_for_item(&candidate.item));
        world.set_payment_context(candidate);
        world.active_mana_keys = Some(candidate.item.mana_activation_key().into_iter().collect());
        world.reachable_with_evidence(&goal, candidate.evidence.as_ref().map(|row| row.threshold))
    }
    pub(super) fn visit_cost_payment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let announcement = self.state.active_announcement();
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
                if !done {
                    done = emit(Action::PayCosts { payment });
                }
            });
        }
        // A closed Mana clause can still spend floating mana, but cannot
        // start a second payment or reopen the mana-ability window.
        if done || self.cast_costs_mana_paid() {
            return done;
        }
        // An earlier nonmana cost may restore a suppressed grant. Offer cost
        // ordering in that case and check the live grant at the Mana clause.
        let improvise = self.item_improvise(&announcement.item);
        let deferred_grant = announcement.item.kind == StackKind::Spell
            && ((!convoke && convoke::item_potential(self, &announcement.item))
                || (!improvise
                    && state.has_ordered_convoke()
                    && announcement
                        .item
                        .source
                        .is_some_and(|s| improvise::potential(self, s.card))));
        if (deferred_grant
            || delve::item_potential(self, &announcement.item)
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
            || announcement.ordered_mill()
            || announcement.nonmana_x()
            || announcement.selected_modal_material().is_some()
            || announcement
                .cost_discount_count()
                .is_some_and(|count| count != 0)
            || announcement
                .additional_cost()
                .is_some_and(|s| matches!(s.kind.payment_kind(), EffectChoiceKind::BlightCost(_)))
            || announcement.has_compound_sneak_cost()
            || announcement.printed_alternative_payment().is_some()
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
            && announcement.cast_costs.is_some()
            && state.cost_completion()
            && emit(Action::BeginOrderedCosts)
        {
            return true;
        }
        let delving = self.item_delve(&announcement.item);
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
        if (convoke || improvise || delving || activation_tap.is_some())
            && (if state.has_ordered_convoke() {
                state.cost_completion()
            } else {
                let purpose = state.payment_purpose(&goal);
                convoke::payable_in(
                    &state,
                    goal.actor,
                    purpose,
                    mana_lots::available(state.mana, &state.lots, purpose),
                    &state.lots,
                    goal.required,
                    goal.generic,
                    &state.convoke_masks(),
                )
            })
            && ((convoke && emit(Action::BeginConvoke))
                || (improvise && emit(Action::BeginImprovise))
                || (delving && emit(Action::BeginDelve))
                || activation_tap.is_some_and(&mut *emit))
        {
            return true;
        }
        state.visit_spell_payment_moves(
            &goal,
            proposed,
            |next| {
                next.reachable_with_evidence(
                    &goal,
                    announcement.evidence.as_ref().map(|e| e.threshold),
                )
            },
            emit,
        ) || state.visit_selected_sacrifice_mana(
            &goal,
            proposed,
            &mut |next| {
                next.reachable_with_evidence(
                    &goal,
                    announcement.evidence.as_ref().map(|e| e.threshold),
                )
            },
            emit,
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_face_up_payment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(request) = self.face_up_payment() else {
            return false;
        };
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
        state.set_purpose(mana_lots::Purpose::face_up(
            self,
            request.object,
            request.method,
        ));
        if !manifest::face_up_prohibited(self, request.object)
            && state.visit_available_payments(&goal, proposed, |payment| {
                emit(Action::PayFaceUp {
                    payment: concrete_payment(payment),
                })
            })
        {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            proposed,
            |step| state.visit_applied(step, &mut |next| next.reachable(&goal)),
            emit,
        ) || self.state.announcing.is_none()
            && state.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| next.guided_mana_resume_fundable(&self.state.pending),
                emit,
            )
    }
    pub(super) fn visit_companion_payment(
        &self,
        player: Player,
        proposed: Option<&Action>,
        mut emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let goal = companions::goal(player);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(mana_lots::Purpose::Other);
        if world.visit_available_payments(&goal, proposed, |payment| {
            emit(Action::PayCompanion {
                payment: concrete_payment(payment),
            })
        }) {
            return true;
        }
        world.visit_distinct_actions(
            &goal,
            proposed,
            |step| {
                world.visit_applied(step, &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::CompanionPayment { player })
                })
            },
            &mut emit,
        ) || self.state.announcing.is_none()
            && world.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| next.guided_mana_resume_fundable(&self.state.pending),
                &mut emit,
            )
    }

    pub(super) fn can_fund_room_unlock(&self, request: RoomUnlockPaymentView) -> bool {
        self.choice_hint(|| {
            let goal = request.goal();
            let mut world = FundingState::from_game(self, &goal);
            world.set_purpose(mana_lots::Purpose::UnlockDoor);
            world.reachable_with_completion(&goal, None, None, &mut |world| {
                request.source_is_current(world) && world.cost_completion()
            })
        })
    }

    pub(super) fn visit_room_unlock_payment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let request = match self.state.room_unlock_payment() {
            Some(value) => value,
            None => return false,
        };
        if !request.source_is_current(self) {
            return false;
        }
        let goal = request.goal();
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(mana_lots::Purpose::UnlockDoor);
        if world.visit_available_payments(&goal, proposed, |payment| {
            emit(Action::PayRoomUnlock {
                payment: concrete_payment(payment),
            })
        }) {
            return true;
        }
        world.visit_distinct_actions(
            &goal,
            proposed,
            |step| {
                world.visit_applied(step, &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::RoomUnlockPayment {
                        player: request.controller,
                    })
                })
            },
            emit,
        ) || self.state.announcing.is_none()
            && world.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| next.guided_mana_resume_fundable(&self.state.pending),
                emit,
            )
    }

    pub(super) fn plot_payment_fundable(&self, request: PlotPaymentView) -> bool {
        self.choice_hint(|| {
            let goal = request.goal();
            let mut state = FundingState::from_game(self, &goal);
            state.set_purpose(request.purpose());
            state.required_plot_payment = Some(&request);
            state.reachable(&goal)
        })
    }

    pub(super) fn visit_plot_payment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(request) = self.plot_payment() else {
            return false;
        };
        if !request.source_is_current(self) {
            return false;
        }
        let goal = request.goal();
        let state = FundingState::from_game(self, &goal);
        if request.can_pay_life(self)
            && state.visit_available_payments(&goal, proposed, |payment| {
                let payment = concrete_payment(payment);
                emit(if request.foretell {
                    Action::PayForetell { payment }
                } else if request.suspend_time.is_some() {
                    Action::PaySuspend { payment }
                } else {
                    Action::PayPlot { payment }
                })
            })
        {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            proposed,
            |step| {
                state.visit_applied(step, &mut |next| {
                    next.guided_mana_resume_fundable(&Pending::PlotPayment {
                        player: request.controller,
                    })
                })
            },
            emit,
        ) || self.state.announcing.is_none()
            && state.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| next.guided_mana_resume_fundable(&self.state.pending),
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

    pub(super) fn visit_resolution_payment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let resolution = self.state.active_resolution();
        let request = resolution.mana_payment.as_ref().or_rollback("mana payment");
        if request.discard {
            let choice = resolution.choice.as_ref().or_rollback("discard choice");
            for object in self.effect_candidates(choice, request.payer) {
                if emit(Action::Discard { card: object.card }) {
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
                let mut selected = linear::IdSet::default();
                for &id in &group.selected {
                    selected.insert(id);
                }
                let mut candidates = self
                    .state
                    .stack
                    .iter()
                    .filter(|item| item.controller == request.payer && !selected.contains(item.id))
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
                if state.visit_available_payments(&goal, proposed, |payment| {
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
            let remaining = request.remaining_mana();
            let purpose = mana_lots::Purpose::Other.with_required(remaining.colored);
            let pool = self.available_mana(player, purpose).map(u128::from);
            let payable = |generic, masks: &[u64; 32]| {
                convoke::payable_in(
                    self,
                    player,
                    purpose,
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
                // Every eligible contributor pays exactly one generic. Removing
                // any one leaves the same count and the same cap.
                let selected_ids = linear::IdSet::objects(selected);
                let choices: Vec<_> = (0..self.state.objects.len())
                    .map(|id| self.object_ref(id as CardId))
                    .filter(|&r| {
                        !selected_ids.contains(linear::identity(Some(r)))
                            && payment.eligible(self, player, r)
                    })
                    .collect();
                let Some(left) = choices.len().checked_sub(1) else {
                    return false;
                };
                let mut masks = [0; 32];
                masks[0] =
                    (left as u64).min(payment.cap().saturating_sub(selected.len() as u64 + 1));
                return payable(remaining.generic - 1, &masks)
                    && choices.into_iter().any(|object| {
                        let action = Action::ChooseWaterbender { object };
                        proposed.is_none_or(|a| *a == action) && emit(action)
                    });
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
            proposed,
            |step| {
                if request.stack_payment.is_none() {
                    // The resolution payment can be declined, but the mana
                    // ability must be able to pay its own costs first.
                    return state.can_fund_mana_ability(step);
                }
                // Once the protected set is locked, spending mana is mandatory.
                state.visit_applied(step, &mut |next| next.reachable(&goal))
            },
            emit,
        ) || self.state.announcing.is_none()
            && state.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| next.guided_mana_resume_fundable(&self.state.pending),
                emit,
            )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    /// Each exact bearer and kind is part of one distributed removal event.
    /// Aggregate its selected units without enumerating pairs of prefix actions.
    fn selected_counter_counts(
        &self,
        requirement: CounterCostRequirement,
        selected: &[(ObjectRef, CounterKind)],
    ) -> Option<Vec<Counters>> {
        if selected.is_empty() {
            return Some(Vec::new());
        }
        let mut counts = legality_work::table(Counters::default(), self.resource_by_id.len());
        for &(object, kind) in selected {
            let id = object.card as usize;
            if *self.resource_by_id.get(id)? == usize::MAX
                || self.reference(object.card) != object
                || requirement.kind.is_some_and(|k| kind != k)
            {
                return None;
            }
            counts[id].add(kind, 1);
        }
        Some(counts)
    }

    #[cfg(feature = "test-support")]
    fn project_counter_cost_removal(&mut self, index: usize, kind: CounterKind, amount: u64) {
        let mut paid = legality_work::table(Counters::default(), self.resource_by_id.len());
        paid[self.resources[index].id as usize] = Counters::of(kind, amount);
        self.project_counter_payments(&paid);
    }

    /// A cost removes its counters simultaneously. Each named row, type
    /// duration and source-linked effect is visited once for the whole group.
    fn project_counter_payments(&mut self, paid: &[Counters]) {
        if paid.is_empty() {
            return;
        }
        let mut updated = legality_work::table(None, paid.len());
        let index = live_counters::Index::new(&self.named_counters, paid.len());
        for (id, cost) in paid.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            let r = self.reference(id as CardId);
            let object = &mut self.resources[self.resource_by_id[id]].object;
            let mut remaining = index.amounts(r, object.counters).to_owned();
            remaining
                .pay(cost)
                .or_rollback("projected counter payment exceeds available counters");
            self.zone_change_turn_history.removed_named_counters[object.controller.index()] |=
                CounterAmounts::from(cost).named_mask();
            object.counters = remaining.hot();
            updated[id] = Some((r, remaining));
        }
        if self.roles().is_some_and(|roles| {
            !roles.basic_land_types.is_empty() || !roles.source_linked_effects.is_empty()
        }) {
            let expires = |row: &subtypes::BasicLandTypesEffectView| {
                updated[row.recipient.card as usize]
                    .as_ref()
                    .is_some_and(|(r, c)| row.expires_with(*r, c))
            };
            let expired_blight = |row: &SourceLinkedEffectView| {
                let id = row.recipient.card as usize;
                row.kind == SourceLinkedEffectKind::BlankLandWhileBlighted
                    && paid[id].get(CounterKind::Blight) != 0
                    && updated[id].as_ref().is_some_and(|(r, c)| {
                        *r == row.recipient && c.get(CounterKind::Blight) == 0
                    })
            };
            let roles = self.roles().or_rollback("active roles");
            if roles.basic_land_types.iter().any(expires)
                || roles.source_linked_effects.iter().any(expired_blight)
            {
                self.prepare_entry_projection();
                let roles = &mut self
                    .entry_projection
                    .as_mut()
                    .or_rollback("entry projection")
                    .roles;
                roles.basic_land_types.retain(|row| !expires(row));
                roles
                    .source_linked_effects
                    .retain(|row| !expired_blight(row));
                live_counters::apply_removals(&mut self.named_counters, &mut updated);
                self.refresh_control_projection();
                return;
            }
        }
        live_counters::apply_removals(&mut self.named_counters, &mut updated);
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
        let Some(paid) = self.selected_counter_counts(requirement, selected) else {
            return false;
        };
        let named = live_counters::Index::new(&self.named_counters, self.resource_by_id.len());
        for (id, cost) in paid.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            let object = self.reference(id as CardId);
            if !additional_costs::counter_cost_bearer(self, self.actor, object, requirement)
                || !named
                    .amounts(object, self.object(object.card).counters)
                    .contains(cost)
            {
                return false;
            }
        }
        let mut after = self.clone();
        after.project_counter_payments(&paid);
        let source_costs_payable = after.obligations(goal)
            || (goal.tap_before_single_counter_cost()
                && self.obligations(goal)
                && after.obligations_with_source_tap(goal, true));
        if !source_costs_payable || !after.reserved_costs_payable(goal) {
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
        let named = live_counters::Index::new(&after.named_counters, after.resource_by_id.len());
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
                let counts = named.amounts(after.reference(r.id), r.object.counters);
                required_kind.map_or_else(|| counts.total(), |kind| u128::from(counts.get(kind)))
            })
            .sum::<u128>();
        available.saturating_sub(reserved) >= u128::from(amount) - selected.len() as u128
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
        if state.temporary_controls.is_some()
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
        for object in state.objects.iter() {
            let card = object.card;
            // Include dormant definitions that could become available after
            // another source taps. Sacrifice grants and borrowed slots can
            // introduce effects outside the tap-only proof.
            if object.zone == Zone::Command
                || object.zone == Zone::Battlefield
                    && (card.borrows_activations()
                        || card.controls_attached()
                        || card.static_fragments().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::AttachmentMana {
                                    sacrifice: true,
                                    ..
                                } | StaticAbilityFragment::AttachmentManaActivation(_)
                            )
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
    ) -> bool {
        self.reachable_with_completion(goal, None, None, &mut |w| {
            w.counter_payment_possible(goal, requirement, selected)
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn current_counter_cost_payable(&self, announcement: &Announcement) -> bool {
        let goal = self.funding_goal(announcement);
        let requirement = match announcement.counter_cost_spec().and_then(|cost| {
            cost.kind
                .counter_requirement(announcement.item.source.map(|source| source.object))
        }) {
            Some(value) => value,
            None => return false,
        };
        let selected = announcement.creature_counter_cost.as_deref();
        // A selectable prefix can depend on future mana abilities. Only
        // keep selecting now if the complete payment fits the live inventory.
        FundingState::from_game(self, &goal).counter_payment_possible(
            &goal,
            requirement,
            selected.map_or(&[], |rows| rows.as_slice()),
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
        let Some(requirement) = spec.kind.counter_requirement(source) else {
            return false;
        };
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
            return world.reachable(&goal);
        }
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(purpose);
        world.fund_counter_cost(&goal, requirement, selected)
    }
}

// A return can follow another cost. Reuse that payment's projected
// battlefield so objects that have already left stay absent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait AttackReturnWorld: CharacteristicWorld {
    fn attack_return_projection(&self, player: Player) -> FundingState<'_>;
}

impl AttackReturnWorld for Game {
    fn attack_return_projection(&self, player: Player) -> FundingState<'_> {
        FundingState::from_game(
            self,
            &FundingGoal {
                actor: player,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            },
        )
    }
}

impl AttackReturnWorld for FundingState<'_> {
    fn attack_return_projection(&self, _: Player) -> FundingState<'_> {
        self.clone()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    // Evaluate the creature on the board where the releasing source is
    // already gone. A different return may have removed the haste grant
    // or the only available copy model since the contributor was chosen.
    pub(super) fn can_release_contributor(
        &self,
        source: ObjectRef,
        id: CardId,
        player: Player,
        preview: &mut enlist::EnlistPreview,
    ) -> bool {
        let mut check = |next: &FundingState<'_>| {
            if next.reference(source.card) == source {
                return false;
            }
            let board = next.projected_event_game();
            ability_evaluation::during_visit(&board, || {
                board.returning_enlist_candidate(
                    source,
                    id,
                    player,
                    enlist::EnlistUse::Tap,
                    preview,
                )
            })
        };
        if self.reference(source.card) == source {
            self.cost_departures(&[source], Zone::Hand, &mut check)
        } else {
            check(self)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn combat_tax_fundable(&self, player: Player, generic: u32) -> bool {
        self.combat_tax_menu_fundable(player, generic, &mut false)
    }

    pub(super) fn combat_tax_menu_fundable(
        &self,
        player: Player,
        generic: u32,
        partial: &mut bool,
    ) -> bool {
        if generic == 0
            && self.enlist_contributors().next().is_none()
            && self.chosen_attack_exertions().next().is_none()
        {
            return self.attack_returns_payable_in(self, player, partial);
        }
        self.choice_hint(|| {
            let goal = FundingGoal {
                reserve: None,
                actor: player,
                required: [0; 6],
                generic,
                source: None,
            };
            let state = FundingState::from_game(self, &goal);
            Self::combat_funding_reachable(&state, &goal, partial)
        })
    }
    pub(super) fn attack_return_candidate<W: CharacteristicWorld + ?Sized>(
        world: &W,
        player: Player,
        id: CardId,
    ) -> bool {
        // CR 118.11: replacements apply to the return event after the
        // enchantment has been chosen as a legal payment.
        let object = world.object(id);
        object.zone == Zone::Battlefield
            && object.controller == player
            && world.kinds(id) & crate::cards::ENCHANTMENT_KIND != 0
    }

    pub(super) fn attack_return_candidates<W: CharacteristicWorld + ?Sized>(
        world: &W,
        player: Player,
    ) -> impl Iterator<Item = CardId> + '_ {
        (0..world.game().state.objects.len())
            .map(|id| id as CardId)
            .filter(move |&id| {
                legality_work::charge(1);
                Self::attack_return_candidate(world, player, id)
            })
    }

    fn attack_returns_payable_in<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        partial: &mut bool,
    ) -> bool {
        let needed = self.attack_returns_due();
        needed == 0
            || ability_evaluation::during_visit(world, || {
                let mut preview = enlist::EnlistPreview::new();
                let enough =
                    Self::enough_attack_returns(world, player, needed, None, None, &mut preview);
                *partial |= preview.limited();
                enough
            })
    }

    // A card normally returns under its owner's control. Defer exceptions
    // to the post-departure entry preview, including a copied replacement.
    pub(super) fn possible_attack_release(object: &Object, player: Player) -> bool {
        if object.zone != Zone::Exile || !object.is_card() {
            return false;
        }
        let card = object.card.front_face();
        object.owner == player
            || card.enters_under_opponent_control()
            || card.entry_copy().is_some()
    }

    // CR 508.1j and 610.3. Each cost is paid separately. An enchantment
    // returned for one cost can immediately release others for later costs.
    // Count public links only for a shortfall, without simulating choices,
    // granting mana or using any triggers that would have to resolve first.
    pub(super) fn enough_attack_returns<W: AttackReturnWorld + ?Sized>(
        world: &W,
        player: Player,
        needed: usize,
        departing: Option<ObjectRef>,
        proposed: Option<ObjectRef>,
        preview: &mut enlist::EnlistPreview,
    ) -> bool {
        let links = &world.game().state.exile_links;
        let mut sources = linear::IdSet::default();
        let available = Self::attack_return_candidates(world, player)
            .take(needed)
            .inspect(|&id| {
                if !links.is_empty() {
                    sources.insert(linear::identity(Some(world.reference(id))));
                }
            })
            .count();
        if available == needed {
            return true;
        }
        let missing = needed - available;
        if missing > links.len() || available == 0 && departing.is_none() {
            return false;
        }
        // A projected control source has already left this world, but its
        // release belongs to the same cost and the links are still public.
        if let Some(source) = departing
            && world.reference(source.card) != source
        {
            sources.insert(linear::identity(Some(source)));
        }
        let hidden = world.game().face_down_exile_identities();
        let exiles_creatures = std::cell::LazyCell::new(|| world.exiles_uncast_creature_entries());
        let payment = std::cell::LazyCell::new(|| world.attack_return_projection(player));
        let mut projected = Vec::new();
        // Reserve only the announced exile incarnations. An unreserved copy
        // of the same card in the same batch is a separate possible payment.
        let mut reserved = linear::IdSet::default();
        for object in world.game().enlist_contributors().chain(proposed) {
            reserved.insert(linear::identity(Some(object)));
        }
        let mut counted = linear::IdSet::default();
        let mut auras = Vec::new();
        for link in legality_work::rows(links) {
            let id = link.exiled.card;
            let key = linear::identity(Some(link.exiled));
            if link.return_zone != Zone::Battlefield
                || !sources.contains(linear::identity(Some(link.source)))
                || hidden.contains(key)
                || world.reference(id) != link.exiled
            {
                continue;
            }
            let object = world.object(id);
            if !Self::possible_attack_release(object, player) {
                continue;
            }
            let card = object.card.front_face();
            let kinds = card.kind_mask();
            if kinds & crate::cards::ENCHANTMENT_KIND == 0 && card.entry_copy().is_none()
                || world.battlefield_entry_prohibited(id, kinds, false)
            {
                continue;
            }
            if card.enters_under_opponent_control()
                || card.entry_copy().is_some()
                || kinds & crate::cards::CREATURE_KIND != 0 && *exiles_creatures
            {
                // Copies, control replacements and Gods below devotion can
                // all change the answer after the source leaves.
                let dual = card.entry_copy().is_some() && reserved.contains(key);
                let key = (card, object.owner, link.source, dual);
                let legal = if let Some((_, legal)) = legality_work::rows(&projected)
                    .iter()
                    .find(|(k, _)| *k == key)
                {
                    *legal
                } else {
                    if projected.len() == combat_menu::CLASSES {
                        preview.mark_partial();
                        continue;
                    }
                    let mut check = |next: &FundingState<'_>| {
                        if next.reference(link.source.card) == link.source {
                            return false;
                        }
                        let board = next.projected_event_game();
                        ability_evaluation::during_visit(&board, || {
                            if dual {
                                board.returning_enlist_candidate(
                                    link.source,
                                    id,
                                    player,
                                    enlist::EnlistUse::TapThenReturn,
                                    preview,
                                )
                            } else {
                                board.released_enchantment_for_attack(
                                    link,
                                    player,
                                    &mut preview.models,
                                )
                            }
                        })
                    };
                    let legal = if departing == Some(link.source) {
                        check(&payment)
                    } else {
                        payment.cost_departures(&[link.source], Zone::Hand, &mut check)
                    };
                    projected.push((key, legal));
                    legal
                };
                if !legal {
                    continue;
                }
            } else if card.aura().is_some() || card.enchants_player() {
                // Auras entering together cannot attach to each other or
                // to the departed source. Bound distinct host scans per
                // world, sharing a witness for repeated identical Auras.
                let key = (card, link.source);
                let legal = if let Some((_, legal)) =
                    legality_work::rows(&auras).iter().find(|(k, _)| *k == key)
                {
                    *legal
                } else {
                    if auras.len() == combat_menu::CLASSES {
                        preview.mark_partial();
                        continue;
                    }
                    let legal = Self::attack_return_aura_has_host(world, player, card, link.source);
                    auras.push((key, legal));
                    legal
                };
                if !legal {
                    continue;
                }
            }
            if counted.insert(key) && counted.len() == missing {
                return true;
            }
        }
        false
    }

    fn released_enchantment_for_attack(
        &self,
        link: &ExileLink,
        player: Player,
        models: &mut usize,
    ) -> bool {
        let exiles_creatures = self.exiles_uncast_creature_entries();
        let payable = |entry: &entries::EntryMove| {
            entry.controller == player
                && entry.entry_kinds() & crate::cards::ENCHANTMENT_KIND != 0
                && !(exiles_creatures && self.uncast_entry_is_projected_creature(entry))
                && (!entry.needs_aura_attachment()
                    || Self::attack_return_aura_has_host(
                        self,
                        player,
                        entry.before.card,
                        link.source,
                    ))
        };
        self.released_attack_cost_form(
            link.exiled.card,
            crate::cards::ENCHANTMENT_KIND,
            models,
            payable,
        )
    }

    // Bound new entry projections across the entire payment inventory.
    // A matching model is only evidence of a possible payment. The actual
    // non-targeted copy choice still belongs to the entering controller.
    pub(super) fn released_attack_cost_form(
        &self,
        id: CardId,
        kinds: u16,
        models: &mut usize,
        mut payable: impl FnMut(&entries::EntryMove) -> bool,
    ) -> bool {
        let mut movement = self.entry_move(id, Zone::Battlefield, false);
        movement.refresh_printed_entry_abilities(self, &mut None, |entry| {
            self.ghost_entry_preview(&entry.replacement_preview())
        });
        self.replace_entry_controller(&mut movement);
        if payable(&movement) {
            return true;
        }
        if !entry_copies::needs_copy(self, &movement) || *models == 0 {
            return false;
        }
        // The released cards are still in exile, so no simultaneous
        // entrant or departed source can serve as a battlefield model.
        let entering = linear::IdSet::default();
        for (index, object) in self.state.objects.rows().enumerate() {
            let id = index as CardId;
            if !matches!(object.zone, Zone::Battlefield | Zone::Graveyard)
                || self.recipe(id).kinds() & kinds == 0
                || !entry_copies::candidate(self, &movement, &entering, id)
            {
                continue;
            }
            *models -= 1;
            let model = self.object_ref(id);
            let choice = entry_copies::chosen_blueprint(
                self,
                &movement,
                model,
                || self.copiable_recipe(model),
                |entry| self.ghost_entry_preview(entry),
            );
            let mut copy = movement.clone();
            entry_copies::apply_choice(&mut copy, model, choice);
            copy.refresh_printed_entry_abilities(self, &mut None, |entry| {
                self.ghost_entry_preview(&entry.replacement_preview())
            });
            self.replace_entry_controller(&mut copy);
            if payable(&copy) {
                return true;
            }
            if *models == 0 {
                break;
            }
        }
        false
    }

    pub(super) fn attack_return_aura_has_host<W: CharacteristicWorld + ?Sized>(
        world: &W,
        player: Player,
        card: Card,
        source: ObjectRef,
    ) -> bool {
        if card.enchants_player() {
            return [player, player.other()].into_iter().any(|target| {
                ability_world::player_aura_can_enchant(world, card, card.name(), player, target)
            });
        }
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        let kinds =
            characteristic_layers::add_nonland_permanent_artifact(world, player, card.kind_mask());
        (0..world.game().state.objects.len()).any(|index| {
            legality_work::charge(1);
            let target = world.reference(index as CardId);
            target != source
                && ability_world::aura_can_enchant_with_kinds(
                    &query,
                    card,
                    TextChanges::default(),
                    player,
                    card.colors(),
                    kinds,
                    || card.fixed_mana_value(),
                    GrantedSubtypes::default,
                    target,
                )
        })
    }

    fn combat_costs_payable_in<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        partial: &mut bool,
    ) -> bool {
        self.attack_exertions_payable_in(world)
            && self.enlist_costs_payable(world, player, None, partial)
            && self.attack_returns_payable_in(world, player, partial)
    }

    fn combat_funding_reachable(
        state: &FundingState<'_>,
        goal: &FundingGoal,
        partial: &mut bool,
    ) -> bool {
        let game = state.game;
        if game.state.attack_enlist.is_none()
            && game.chosen_attack_exertions().next().is_none()
            && game.attack_returns_due() == 0
        {
            return state.reachable(goal);
        }
        state.reachable_with_completion(goal, None, None, &mut |world| {
            game.combat_costs_payable_in(world, goal.actor, partial) && world.cost_completion()
        })
    }
    /// Returning a control source can release other enchantments before
    /// their costs are paid. Index those sources once per menu. Ordinary
    /// returns retain all other candidates without a projected board scan.
    fn attack_return_control_sources(&self, due: usize) -> Vec<bool> {
        let Some(controls) = self.controls().filter(|_| due > 1) else {
            return Vec::new();
        };
        let mut sources = legality_work::table(false, self.state.objects.len());
        for &id in self.attachment_sources() {
            if self.object(id).card.controls_attached() {
                sources[id as usize] = true;
            }
        }
        for row in &controls.effects {
            if let Some(source) = row.attachment {
                sources[source.card as usize] = true;
            }
        }
        if let Some(roles) = self.roles() {
            for row in &roles.source_linked_effects {
                if row.kind.changes_control() {
                    sources[row.source.card as usize] = true;
                }
            }
        }
        sources
    }

    fn visit_attack_returns(
        &self,
        goal: &FundingGoal,
        due: usize,
        proposed: Option<&Action>,
        partial: &mut bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let only = match proposed {
            Some(Action::ChooseAttackReturn { object }) => Some(*object),
            Some(_) => return false,
            None => None,
        };
        let controls = self.attack_return_control_sources(due);
        // Returning a creature reserved for another cost must wait until
        // that cost is paid. Enlist also depends on type, control and haste.
        let mut reserved = Vec::new();
        for object in self.chosen_attack_exertions() {
            if reserved.is_empty() {
                reserved = legality_work::table(false, self.state.objects.len());
            }
            reserved[object.card as usize] = true;
        }
        let enlist = self.enlist_contributors().next().is_some();
        // When the declaration depends on a release, an apparently ordinary
        // payment may remove the last Aura host or a legal model for a copy.
        let requires_release = due > 1
            && !self.state.exile_links.is_empty()
            && Self::attack_return_candidates(self, goal.actor)
                .take(due)
                .count()
                < due;
        let state = OnceCell::new();
        let mut projections = 0;
        self.entry_candidate_ids(only).any(|index| {
            legality_work::charge(1);
            let id = index as CardId;
            if reserved.get(index) == Some(&true)
                || !Self::attack_return_candidate(self, goal.actor, id)
            {
                return false;
            }
            let object = self.object_ref(id);
            if requires_release || enlist || controls.get(index) == Some(&true) {
                // Each departure can read the whole board. Bound indexed
                // suggestions as in the combat menu. An exact proposal
                // always receives its own single projection.
                if projections == combat_menu::CLASSES {
                    *partial = true;
                    return false;
                }
                projections += 1;
                let world = state.get_or_init(|| FundingState::from_game(self, goal));
                if !world.cost_departures(&[object], Zone::Hand, &mut |next| {
                    ability_evaluation::during_visit(next, || {
                        let mut preview = enlist::EnlistPreview::new();
                        let enough = self.enlist_costs_payable(
                            next,
                            goal.actor,
                            Some((due - 1, object)),
                            partial,
                        ) && Self::enough_attack_returns(
                            next,
                            goal.actor,
                            due - 1,
                            Some(object),
                            None,
                            &mut preview,
                        );
                        *partial |= preview.limited();
                        enough
                    })
                }) {
                    return false;
                }
            }
            emit(Action::ChooseAttackReturn { object })
        })
    }

    pub(super) fn visit_combat_tax_payment(
        &self,
        proposed: Option<&Action>,
        partial: &mut bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        // An abort is legal only when it has a declaration to restore.
        let payment = self
            .state
            .combat_payment
            .as_ref()
            .filter(|payment| payment.pending() == self.state.pending)
            .or_rollback("combat payment");
        self.state
            .cast_rollback
            .as_ref()
            .or_rollback("combat checkpoint");
        let cancel = match payment.declaration {
            CombatDeclaration::Attack(_) => Action::AbortAttackPayment,
            CombatDeclaration::Block(_) => Action::AbortBlockPayment,
        };
        if emit(cancel) {
            return true;
        }
        let goal = FundingGoal {
            reserve: None,
            actor: payment.player,
            required: [0; 6],
            generic: payment.generic,
            source: None,
        };
        if payment.generic == 0 {
            if payment.return_enchantments == 0
                || !self.attack_exertions_payable_in(self)
                || !self.enlist_costs_payable(self, payment.player, None, partial)
            {
                return false;
            }
            // CR 508.1j. Each chosen cost may precede any return. After
            // the final return, settle the remaining costs together.
            for contributor in self.enlist_contributors() {
                // A reservation can depend on a future type change or haste
                // grant. Pay it only when it is actually eligible to tap.
                if enlist::eligible_contributor(self, payment.player, contributor)
                    && emit(Action::PayEnlist { contributor })
                {
                    return true;
                }
            }
            for (attacker, ability_line) in self.unpaid_attack_exertions() {
                if emit(Action::PayAttackExert {
                    attacker,
                    ability_line,
                }) {
                    return true;
                }
            }
            return self.visit_attack_returns(
                &goal,
                payment.return_enchantments,
                proposed,
                partial,
                emit,
            );
        }
        let state = FundingState::from_game(self, &goal);
        if self.combat_costs_payable_in(self, payment.player, partial)
            && state.visit_available_payments(&goal, proposed, |mana| {
                emit(payment.payment_action(concrete_payment(mana)))
            })
        {
            return true;
        }
        state.visit_distinct_actions(
            &goal,
            proposed,
            |step| {
                state.visit_applied(step, &mut |next| {
                    Self::combat_funding_reachable(next, &goal, partial)
                })
            },
            emit,
        ) || self.state.announcing.is_none()
            && state.visit_selected_sacrifice_mana(
                &goal,
                proposed,
                &mut |next| Self::combat_funding_reachable(next, &goal, partial),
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
        let Some(source) = a.item.source else {
            return false;
        };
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
        world.reachable(&goal)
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
            bonus.visit_replaced_production(production, |replaced| {
                bonus.visit(replaced, |bonus| {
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
                                        exile_damaged_if_dies_this_turn: false,
                                        exile_damaged_creatures_only: false,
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
            })
        };
        if let Some(output) = &a.mana_output {
            let amount = output.fallback_amount(&a.item);
            if let Some(split) = output.unselected_split(self, amount) {
                if let Some(production) = selected {
                    return split.contains(production) && finish(production);
                }
                return self.visit_projected_mana_split(split, &bonus, finish);
            }
            if let ManaProduction::Combination { mask, amount } = output.recipe
                && output.choice.is_none()
            {
                let domain = source_counter_cost::CounterMana::new(
                    mask,
                    self.projected_mana_split_capacity(&bonus),
                );
                let preferred = self
                    .game
                    .mana_output_parent_goal()
                    .map_or([0; 6], |goal| self.preferred_mana_allocation(&goal, &bonus));
                return domain.visit(amount, selected, preferred, finish);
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
        // Reaching a non-announcement resume completed every mana frame. Only
        // the now-finished chain is retired; a repeatable converter may run anew.
        next.active_mana_keys = Some(Default::default());
        if let Pending::FaceUpPayment { .. } = pending {
            next.required_face_up = self.game.face_up_payment().map(|r| r.object);
        }
        if let Pending::PlotPayment { .. } = pending {
            next.required_plot_payment = self.game.plot_payment();
        }
        next.reachable_with_completion(&goal, None, None, &mut |world| {
            let valid = match pending {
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
        if let Some((parent, _)) = self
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
            world.active_mana_keys = Some(Default::default());
            world
        }
    }
    pub(super) fn mana_output_parent_goal(&self) -> Option<FundingGoal> {
        let a = self.state.announcing.as_ref()?;
        self.state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.last())
            .map(|frame| self.funding_goal(&frame.announcement))
            .or_else(|| {
                a.mana_output
                    .as_ref()?
                    .resume
                    .as_deref()
                    .and_then(|pending| self.guided_mana_goal(pending))
            })
    }

    pub(super) fn visit_fundable_mana_counter_amounts(
        &self,
        requested: Option<u64>,
        emit: &mut dyn FnMut(u64) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let key = a.item.mana_activation_key()?;
        let (kind, _) = key
            .definition
            .activation(key.ability)
            .variable_counter_mana()?;
        let goal = self.mana_output_parent_goal()?;
        let mut world = self.paid_mana_parent_world(a);
        // This projection completes the current child while preserving every
        // other open announcement's reservations.
        let mut active = self.active_mana_activation_keys();
        active.retain(|candidate| *candidate != key);
        world.active_mana_keys = Some(active.into());
        let card = key.source.card;
        let resource = world.resource_by_id[card as usize];
        if resource >= world.resources.len() {
            return Some(false);
        }
        // Query the amount independently of the eventual allocation.
        let proposed = requested.map(|amount| Action::AnnounceMana {
            card,
            ability: key.ability,
            counter_payment: Counters::of(kind, amount),
            production: [0; 6],
        });
        // Candidate allocations for the same counter payment are contiguous.
        // Expose each quantity only once, after finding a valid allocation.
        let mut proven = None;
        Some(
            world
                .mana_moves_for(&goal, Some(resource), proposed.as_ref())
                .steps
                .iter()
                .filter(|step| step.ability == Some(key.ability))
                .any(|step| {
                    let amount = step.counters.get(kind);
                    if proven == Some(amount)
                        || !world.visit_applied(step, &mut |next| next.paid_mana_parent_fundable(a))
                    {
                        return false;
                    }
                    proven = Some(amount);
                    emit(amount)
                }),
        )
    }

    pub(super) fn mana_output_choice_fundable(&self, production: Mana) -> bool {
        let a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        };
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
        let choice = match match self.state.mana_lots.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .tap_bonus
        .as_ref()
        {
            Some(value) => value,
            None => return false,
        };
        self.tapped_mana_completion_fundable(
            choice.player,
            choice.previous.as_ref(),
            [0; 6],
            None,
            |emit| choice.visit_output(bonus, emit),
        )
    }

    pub(super) fn tap_production_output_fundable(
        &self,
        actor: Player,
        previous: Option<&Pending>,
        production: Mana,
        quality: Option<mana_lots::Quality>,
        receipt: &mana_tap_bonus::ManaTapReceipt,
    ) -> bool {
        self.tapped_mana_completion_fundable(actor, previous, production, quality, |emit| {
            receipt.visit(production, emit)
        })
    }

    fn tapped_mana_completion_fundable(
        &self,
        actor: Player,
        previous: Option<&Pending>,
        production: Mana,
        quality: Option<mana_lots::Quality>,
        visit: impl FnOnce(&mut dyn FnMut(&mana_tap_bonus::TapBonusOutput) -> bool) -> bool,
    ) -> bool {
        let pool = self.state.players[actor.index()].mana;
        if pool
            .into_iter()
            .zip(production)
            .any(|(held, output)| held.checked_add(output).is_none())
        {
            return false;
        }
        // A foreign choice can strand the parent. The committed mana event
        // still finishes with a representable output before cast rollback.
        let guided = !self.mana_output_escaping();
        if let Some(a) = self.state.announcing.as_ref().filter(|_| guided) {
            let goal = self.funding_goal(a);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                a.item.kind == StackKind::Spell && convoke::item_potential(self, &a.item),
            );
            world.set_purpose(self.purpose_for_item(&a.item));
            world.set_payment_context(a);
            visit(&mut |output| {
                world
                    .with_completed_tap_mana(production, quality, output)
                    .is_some_and(|completed| {
                        completed.reachable_with_evidence(
                            &goal,
                            a.evidence.as_ref().map(|e| e.threshold),
                        )
                    })
            })
        } else if let Some((pending, goal)) = previous
            .filter(|_| guided)
            .and_then(|pending| self.guided_mana_goal(pending).map(|goal| (pending, goal)))
        {
            let world = FundingState::from_game(self, &goal);
            visit(&mut |output| {
                world
                    .with_completed_tap_mana(production, quality, output)
                    .is_some_and(|completed| completed.guided_mana_resume_fundable(pending))
            })
        } else {
            visit(&mut |output| {
                pool.into_iter()
                    .zip(production)
                    .zip(output.total)
                    .all(|((held, base), bonus)| {
                        u64::from(held) + u64::from(base) + u64::from(bonus) <= u64::from(u32::MAX)
                    })
            })
        }
    }
}
