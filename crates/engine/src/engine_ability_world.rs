//! Borrowed earlier-layer facts shared by actual and speculative mana worlds.
//! The overlay decides presence, control, counters and life; no cached ability
//! status from the real game is carried across a virtual sacrifice or payment.
use super::*;

#[cfg(feature = "test-support")]
thread_local! {
    static ACTIVATION_TAX_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SACRIFICE_PROHIBITION_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static MANA_GRANT_PROVIDER_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(feature = "test-support")]
impl Game {
    pub fn take_activation_tax_provider_rows() -> usize {
        ACTIVATION_TAX_PROVIDER_ROWS.replace(0)
    }

    pub fn take_sacrifice_prohibition_provider_rows() -> usize {
        SACRIFICE_PROHIBITION_PROVIDER_ROWS.replace(0)
    }

    pub fn take_mana_grant_provider_rows() -> usize {
        MANA_GRANT_PROVIDER_ROWS.replace(0)
    }
}

pub(super) fn sacrifice_prohibition_provider_row() {
    legality_work::charge(1);
    #[cfg(feature = "test-support")]
    SACRIFICE_PROHIBITION_PROVIDER_ROWS
        .set(SACRIFICE_PROHIBITION_PROVIDER_ROWS.get().saturating_add(1));
}

use crate::cards::{
    ActivationGenericReduction, ActivationReductionAmount, LiveStatRecipients, LiveStaticEffect,
    StaticAbilityFragment,
};

#[cfg(feature = "test-support")]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
thread_local! {
    /// Synthetic selective protection; no authored provider uses this fixture.
    pub(super) static TEST_SACRIFICE_PROHIBITED_OBJECT: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    /// Test-only provider identity; the query still uses live control and ability layers.
    pub(super) static TEST_SACRIFICE_PROHIBITOR: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_EXILE_PROHIBITOR: std::cell::Cell<Option<ObjectRef>> = const { std::cell::Cell::new(None) };
    pub(super) static TEST_ENTRY_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
thread_local! {
    static LOYALTY_GRANT_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static MOX_AMBER_COLOR_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_loyalty_grant_scans() -> usize {
        LOYALTY_GRANT_SCANS.replace(0)
    }
    pub fn take_mox_amber_color_rows() -> usize {
        MOX_AMBER_COLOR_ROWS.replace(0)
    }
}

fn has_loyalty_activation_grant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> bool {
    #[cfg(feature = "test-support")]
    LOYALTY_GRANT_SCANS.set(LOYALTY_GRANT_SCANS.get().saturating_add(1));
    cast_origins::has_fragment(world, player, |fragment| {
        matches!(
            fragment,
            StaticAbilityFragment::ControlledPlaneswalkerLoyaltyTwice
        )
    })
}

/// Distinct protection effects from printed, linked and resolution-created abilities.
/// Only matching qualities are presented during damage prevention ordering.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct ProtectionMatches {
    pub(super) subtype: bool,
    pub(super) each_color_preserving_auras: bool,
    qualities: u8,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ProtectionMatches {
    fn add(&mut self, rule: ability_order::SourceProtection) {
        use ability_order::SourceProtection;
        match rule {
            SourceProtection::Quality(quality) => self.qualities |= 1 << quality as u8,
            SourceProtection::EachColorPreservingAuras => self.each_color_preserving_auras = true,
            SourceProtection::Any(_) | SourceProtection::Creature(_) => self.subtype = true,
        }
    }
    pub(super) fn any(&self) -> bool {
        self.each_color_preserving_auras || self.prevents_enchanting()
    }
    // CR 702.16. The exception belongs only to the particular grant that supplies it.
    pub(super) fn prevents_enchanting(&self) -> bool {
        self.subtype || self.qualities != 0
    }
    pub(super) fn qualities(&self) -> impl Iterator<Item = crate::cards::ProtectionQuality> {
        use crate::cards::ProtectionQuality::*;
        [
            Artifacts,
            Enchantments,
            Monocolored,
            OpposingCreatures,
            NonHumanCreatures,
            Instants,
            Creatures,
        ]
        .into_iter()
        .filter(|&quality| self.qualities & (1 << quality as u8) != 0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait CharacteristicWorld {
    fn departed_source_power(&self, source: ObjectRef) -> Option<i128> {
        self.game()
            .contributor_source_facts(source)
            .map(|facts| facts.power)
    }
    fn departed_source_counter_count(&self, _source: ObjectRef, _kind: CounterKind) -> Option<u64> {
        None
    }
    fn power(&self, id: CardId) -> i128 {
        characteristic_query::CharacteristicQuery::in_world(self)
            .stats(id)
            .power
    }
    fn effective_keywords(&self, id: CardId) -> Keywords {
        characteristic_query::CharacteristicQuery::in_world(self).keywords(id)
    }
    fn controlled_creature_power_at_least(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        minimum: i32,
    ) -> usize {
        characteristic_query::CharacteristicQuery::in_world(self).controlled_creature_power_count(
            player,
            exclude,
            i128::from(minimum)..,
        )
    }
    /// Reuse one layer evaluation for the whole group. A CharacteristicQuery
    /// implements this directly so evaluating a quantity never wraps an active
    /// query in another query.
    fn visit_controlled_creature_stats(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        visit: &mut dyn FnMut(Stats),
    ) {
        characteristic_query::CharacteristicQuery::in_world(self)
            .with_stat_provider_index()
            .visit_controlled_creature_stats(player, exclude, visit);
    }
    /// A negative maximum remains meaningful until converted to an amount.
    fn greatest_creature_toughness(&self, player: Player) -> i128 {
        let mut greatest = None;
        self.visit_controlled_creature_stats(player, None, &mut |stats| {
            greatest = Some(greatest.map_or(stats.toughness, |n: i128| n.max(stats.toughness)));
        });
        greatest.unwrap_or(0)
    }
    fn distinct_controlled_creature_powers(&self, controller: Player) -> usize {
        characteristic_query::CharacteristicQuery::in_world(self)
            .distinct_controlled_creature_powers(controller)
    }

    fn controls_greatest_creature_stat(
        &self,
        player: Player,
        stat: fn(Stats) -> i128,
        allow_opposing_tie: bool,
    ) -> bool {
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let mut greatest: [Option<i128>; 2] = [None; 2];
        for id in 0..self.game().state.objects.len() {
            let id = id as CardId;
            let object = self.object(id);
            if object.zone == Zone::Battlefield && self.kinds(id) & 1 != 0 {
                let value = stat(query.stats(id));
                let best = &mut greatest[object.controller.index()];
                *best = Some(best.map_or(value, |previous| previous.max(value)));
            }
        }
        let own = greatest[player.index()];
        let other = greatest[player.other().index()];
        own.is_some() && (own > other || allow_opposing_tie && own == other)
    }
    fn game(&self) -> &Game;
    // Only an immutable borrow inside a scoped visitor can reuse its
    // own ability evaluation. Other overlays keep independent queries.
    fn layer_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        None
    }
    // Exact relation rows can be shared by wrappers that preserve zones,
    // incarnations, attachment links and their order.
    fn characteristic_row_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        self.layer_owner()
    }
    fn day_night(&self) -> Option<crate::cards::DayNight> {
        self.game().state.day_night
    }
    fn projected_craft_materials(&self, _source: ObjectRef) -> &[ObjectRef] {
        &[]
    }
    fn void_active_this_turn(&self) -> bool {
        self.game().state.void_active_this_turn
    }
    fn borrowed_slots_state(&self) -> &borrowed_activations::SlotRows {
        &self.game().state.borrowed_slots
    }
    fn borrowed_slots(&self) -> &[borrowed_activations::SlotRow] {
        self.borrowed_slots_state()
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn graveyard_borrowing_state(&self) -> &graveyard_borrowing::Rows {
        &self.game().state.graveyard_borrowing
    }
    fn graveyard_borrowing(&self) -> &[graveyard_borrowing::Row] {
        self.graveyard_borrowing_state()
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn artifact_activated_this_turn(&self, player: Player) -> bool {
        let state = &self.game().state;
        if state.players[player.index()]
            .turn_facts
            .artifact_activated_this_turn
        {
            return true;
        }
        // A parent ability whose cost has been locked has already begun activation.
        // It takes precedence over mana abilities activated in its payment window.
        let reserves =
            |a: &Announcement| a.item.controller == player && a.item.began_artifact_activation();
        state
            .announcing
            .as_ref()
            .is_some_and(|a| a.total_cost.is_some() && reserves(a))
            || state
                .mana_announcement_stack
                .as_ref()
                .is_some_and(|ancestors| {
                    ancestors.iter().any(|frame| reserves(&frame.announcement))
                })
    }
    fn is_exact_artifact_permanent(&self, object: ObjectRef) -> bool {
        self.reference(object.card) == object
            && self.object(object.card).zone == Zone::Battlefield
            && self.kinds(object.card) & 16 != 0
    }
    fn exhaust_activated_this_turn(&self, player: Player) -> bool {
        self.game().state.players[player.index()]
            .turn_facts
            .exhaust_activated_this_turn
    }
    fn has_enduring_story(&self, player: Player) -> bool {
        self.game().state.players[player.index()].enduring_story
    }
    fn has_citys_blessing(&self, player: Player) -> bool {
        self.game().state.players[player.index()].citys_blessing
    }
    fn static_sources(&self) -> &[CardId] {
        legality_work::rows(&self.game().state.static_sources)
    }
    fn contributor_providers(
        &self,
    ) -> Option<std::rc::Rc<characteristic_query::ContributorProviders>> {
        ability_evaluation::contributor_providers(self)
    }

    /// Only possible providers need to be tested against a particular source.
    /// Do not cache the result of that test or the live ability-layer check.
    fn contributor_sources(
        &self,
        select: fn(&characteristic_query::ContributorProviders) -> &[CardId],
    ) -> impl Iterator<Item = CardId> + '_ {
        let index = self.contributor_providers();
        let (ordinary, count) = match &index {
            Some(index) => (&[][..], select(index).len()),
            None => (self.static_sources(), 0),
        };
        legality_work::charge(count);
        ordinary.iter().copied().chain(
            (0..count)
                .map(move |slot| select(index.as_ref().or_rollback("static provider index"))[slot]),
        )
    }
    fn trigger_multiplier_sources(&self) -> &[CardId] {
        trigger_multiplicity::TriggerMultiplicityState::providers(self.game())
    }
    fn attachment_sources(&self) -> &[CardId] {
        legality_work::rows(&self.game().state.attachment_sources)
    }
    fn has_attachment_sources(&self) -> bool {
        !self.game().state.attachment_sources.is_empty()
    }
    fn controls(&self) -> Option<&continuous_control::ControlState> {
        self.game().state.controls.as_deref()
    }
    fn creatures_died(&self) -> u64 {
        self.game().state.creatures_died_this_turn
    }
    fn nontoken_creatures_died(&self) -> u64 {
        self.game().state.nontoken_creatures_died_this_turn
    }
    fn non_zombie_creature_died(&self) -> bool {
        self.game().state.non_zombie_creature_died_this_turn
    }
    fn controlled_creatures_died(&self, player: Player) -> u64 {
        self.game().state.players[player.index()].controlled_creatures_died_this_turn
    }
    fn card_left_graveyard(&self, player: Player) -> bool {
        self.graveyard_departure_count(player) > 0
    }
    fn graveyard_departure_count(&self, player: Player) -> u64 {
        self.game().state.players[player.index()].cards_left_graveyard_this_turn
    }
    fn food_sacrificed(&self, player: Player) -> bool {
        self.game().state.players[player.index()].food_sacrificed_this_turn
    }
    fn permanents_sacrificed(&self, player: Player) -> u64 {
        self.game().state.players[player.index()].permanents_sacrificed_this_turn
    }
    fn zone_change_turn_history(&self) -> turn_facts::ZoneChangeTurnHistory {
        self.game().zone_change_turn_history()
    }
    fn roles(&self) -> Option<&roles::RoleState> {
        self.game().state.roles.as_deref()
    }
    fn entry_rows(&self) -> &entry_choices::Rows {
        &self.game().state.entry_values
    }
    fn entry_values(&self) -> &[entry_choices::ChoiceRow] {
        self.entry_rows()
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn raw_entry_value(&self, object: ObjectRef) -> Option<EntryChoiceValue> {
        ability_evaluation::entry(self, object).map(|r| r.value)
    }
    fn entry_value(&self, object: ObjectRef) -> Option<EntryChoiceValue> {
        // Fresh choices belong to the copied ability’s acquisition, not merely
        // its physical object. Older choices remain dormant under a later copy.
        ability_evaluation::entry(self, object)
            .filter(|r| r.origin == self.ability_origin(object.card))
            .map(|r| r.value)
    }

    /// Costs use the actual source's current name, independent of the card
    /// defining an indexed, borrowed or externally granted ability.
    fn fixed_mana_choice_can_be_late(&self, source: CardId, definition: Card, index: u16) -> bool {
        let mut cost = definition.activation(index).cost;
        cost.tap = false;
        cost != ActivationCost::ZERO
            || definition.activation_put_counter(index).is_some()
            || self.named_activation_generic_increase(source) != 0
    }
    fn controlled_activation_discounts(
        &self,
        actor: Player,
        source: CardId,
        activation: Option<&ActivatedAbility>,
    ) -> power_up::ActivationDiscounts {
        let subject = self.object(source);
        let mut discounts = power_up::ActivationDiscounts::default();
        let mut query = None;
        let mut graveyard_creature = None;
        for id in self.contributor_sources(|index| &index.activations.reductions) {
            let provider = self.object(id);
            if provider.zone != Zone::Battlefield
                || (provider.controller != actor && provider.controller != subject.controller)
            {
                continue;
            }
            for fragment in self.definition(id).static_fragments() {
                let (amount, leave_one_mana) = match *fragment {
                    StaticAbilityFragment::ControlledActivationReduction {
                        kinds,
                        amount,
                        leave_one_mana,
                    } if subject.zone == Zone::Battlefield => {
                        if let ActivationReductionAmount::FirstArtifactActivation(_) = amount {
                            if provider.controller != actor
                                || self.artifact_activated_this_turn(actor)
                                || self.kinds(source) & 16 == 0
                            {
                                continue;
                            }
                        } else if provider.controller != subject.controller {
                            continue;
                        }
                        if kinds != 0 && self.kinds(source) & kinds == 0 {
                            continue;
                        }
                        (amount, leave_one_mana)
                    }
                    StaticAbilityFragment::ControllerNonmanaActivationReduction {
                        generic,
                        leave_one_mana,
                    } if provider.controller == actor
                        // Intrinsic and granted mana actions have no printed template.
                        && activation.is_some_and(|ability| ability.mana_production().is_none()) =>
                    {
                        (ActivationReductionAmount::Fixed(generic), leave_one_mana)
                    }
                    StaticAbilityFragment::GraveyardCreatureActivationReduction(generic)
                        if provider.controller == actor
                            && subject.owner == actor
                            && subject.zone == Zone::Graveyard
                            && subject.is_card()
                            && *graveyard_creature
                                .get_or_insert_with(|| self.kinds(source) & 1 != 0) =>
                    {
                        (ActivationReductionAmount::Fixed(generic), false)
                    }
                    _ => continue,
                };
                let query = query.get_or_insert_with(|| {
                    characteristic_query::CharacteristicQuery::in_world(self)
                });
                if !query.continuous_fragment_available(id, |candidate| {
                    std::ptr::eq(candidate, fragment)
                }) {
                    continue;
                }
                let amount = match amount {
                    ActivationReductionAmount::Fixed(amount)
                    | ActivationReductionAmount::FirstArtifactActivation(amount) => {
                        u64::from(amount)
                    }
                    ActivationReductionAmount::ProviderPower => {
                        u64::try_from(query.stats(id).power.max(0)).unwrap_or(u64::MAX)
                    }
                };
                let total = if leave_one_mana {
                    &mut discounts.leave_one
                } else {
                    &mut discounts.ordinary
                };
                *total = total.saturating_add(amount);
            }
        }
        discounts
    }

    #[cfg(feature = "test-support")]
    fn activation_generic_discount(
        &self,
        source: CardId,
        definition: Card,
        ability: u16,
    ) -> power_up::ActivationDiscounts {
        self.activation_generic_discount_for_actor(
            self.object(source).controller,
            source,
            definition,
            ability,
        )
    }

    fn activation_generic_discount_for_actor(
        &self,
        actor: Player,
        source: CardId,
        definition: Card,
        ability: u16,
    ) -> power_up::ActivationDiscounts {
        let controller = self.object(source).controller;
        let authored = definition
            .activation_generic_reductions(ability)
            .map(|reduction| {
                let (value, multiplier) = match reduction {
                    ActivationGenericReduction::Stat { value, multiplier } => (
                        self.game().stat_value_in_world(
                            self,
                            value,
                            self.reference(source),
                            controller,
                        ),
                        multiplier,
                    ),
                    ActivationGenericReduction::SourcePower => (self.power(source), 1),
                };
                u32::try_from(value.max(0))
                    .unwrap_or(u32::MAX)
                    .saturating_mul(multiplier)
            })
            .fold(0u32, u32::saturating_add);
        let subtype =
            definition
                .activation_subtype_discount(ability)
                .map_or(0, |(subtype, other)| {
                    (0..self.game().state.objects.len())
                        .filter(|&id| {
                            let id = id as CardId;
                            let object = self.object(id);
                            object.zone == Zone::Battlefield
                                && (!other || id != source)
                                && object.controller == controller
                                && self.subtypes(id).has(object.card, subtype)
                        })
                        .count()
                        .try_into()
                        .unwrap_or(u32::MAX)
                });
        let power_up =
            if definition.power_up_abilities().contains(&ability) && self.kinds(source) & 1 != 0 {
                (0..self.game().state.objects.len())
                    .filter_map(|id| {
                        let id = id as CardId;
                        let object = self.object(id);
                        (id != source
                            && object.zone == Zone::Battlefield
                            && object.controller == controller
                            && self.printed_abilities_available(id))
                        .then_some(object.card.power_up_other_creature_reduction())
                    })
                    .fold(0u32, u32::saturating_add)
            } else {
                0
            };
        let artifact_token = if self.object(source).zone == Zone::Battlefield
            && self.object(source).is_token()
            && self.kinds(source) & 16 != 0
        {
            let query = characteristic_query::CharacteristicQuery::in_world(self);
            self.static_sources().iter().copied().filter(|&id| {
                let provider = self.object(id);
                provider.zone == Zone::Battlefield && provider.controller == controller
            }).fold(0u32, |total, id| {
                self.definition(id).static_fragments().fold(total, |total, fragment| {
                    if let crate::cards::StaticAbilityFragment::ArtifactTokenActivationReduction(amount) = *fragment
                        && query.continuous_fragment_available(id, |candidate| std::ptr::eq(candidate, fragment))
                    {
                        total.saturating_add(amount)
                    } else {
                        total
                    }
                })
            })
        } else {
            0
        };
        let equip = self.stored_recipe(source).map_or(0, |recipe| {
            let reduction = recipe.exceptions.equip_generic_reduction;
            if reduction != 0
                && self.object(source).zone == Zone::Battlefield
                && definition.activation(ability).is_equip()
                && !self.face_down(source)
                && self.printed_abilities_available(source)
            {
                reduction
            } else {
                0
            }
        });
        let other_equip = if definition.activation(ability).is_equip()
            && self.object(source).zone == Zone::Battlefield
            && self.is_equipment(source)
        {
            self.equip_activation_reduction(actor, source)
        } else {
            0
        };
        let ninjutsu = if definition.activation(ability).is_ninjutsu() {
            self.static_sources()
                .iter()
                .copied()
                .filter(|&id| {
                    let provider = self.object(id);
                    provider.zone == Zone::Battlefield && provider.controller == actor
                })
                .flat_map(|id| {
                    self.definition(id)
                        .static_fragments()
                        .filter_map(move |fragment| {
                            let crate::cards::StaticAbilityFragment::NinjutsuActivationReduction(
                                amount,
                            ) = *fragment
                            else {
                                return None;
                            };
                            self.fragment_available(id, |candidate| {
                                std::ptr::eq(candidate, fragment)
                            })
                            .then_some(amount)
                        })
                })
                .fold(0u32, u32::saturating_add)
        } else {
            0
        };
        let ordinary = exhaust::generic_discount(self, source, definition, ability)
            .saturating_add(ninjutsu)
            .saturating_add(authored)
            .saturating_add(equip)
            .saturating_add(other_equip)
            .saturating_add(power_up)
            .saturating_add(artifact_token)
            .saturating_add(subtype)
            .saturating_add(
                definition
                    .activation_counter_discount(ability)
                    .map_or(0, |kind| {
                        self.counter_count(source, kind)
                            .try_into()
                            .unwrap_or(u32::MAX)
                    }),
            );
        let mut discounts = self
            .controlled_activation_discounts(actor, source, Some(definition.activation(ability)))
            .with_ordinary(u64::from(ordinary));
        if definition.activation(ability).guard == ActivationGuard::Boast {
            discounts = discounts.with_ordinary(boast::generic_discount(self, actor));
        }
        discounts
    }
    fn equip_activation_reduction(&self, actor: Player, source: CardId) -> u32 {
        let query = std::cell::OnceCell::new();
        self.static_sources()
            .iter()
            .copied()
            .filter(|&id| {
                let provider = self.object(id);
                provider.zone == Zone::Battlefield && provider.controller == actor
            })
            .flat_map(|id| {
                self.definition(id)
                    .static_fragments()
                    .map(move |fragment| (id, fragment))
            })
            .filter_map(|(id, fragment)| {
                let amount = match *fragment {
                    StaticAbilityFragment::OtherEquipActivationReduction(amount)
                        if id != source =>
                    {
                        amount
                    }
                    StaticAbilityFragment::EquipActivationReductionIf { amount, condition }
                        if self.game().stat_value_in_world(
                            self,
                            condition,
                            self.reference(id),
                            actor,
                        ) != 0 =>
                    {
                        amount
                    }
                    _ => return None,
                };
                query
                    .get_or_init(|| characteristic_query::CharacteristicQuery::in_world(self))
                    .continuous_fragment_available(id, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    })
                    .then_some(amount)
            })
            .fold(0, u32::saturating_add)
    }

    fn activation_power_up_costs(
        &self,
        object: ObjectRef,
        definition: Card,
        ability: u16,
    ) -> Option<Box<power_up::ActivationCostReductions>> {
        if !definition.power_up_abilities().contains(&ability) {
            return None;
        }
        let source = self.object(object.card);
        let reductions = if source.zone == Zone::Battlefield
            && self.reference(object.card) == object
            && self.entered_this_turn(object)
        {
            self.recipe(object.card).power_up_mana_reductions()
        } else {
            vec![ManaCost {
                colored: [0; 6],
                generic: 0,
            }]
        };
        Some(Box::new(power_up::ActivationCostReductions {
            reductions: reductions.into(),
            ..Default::default()
        }))
    }
    fn projected_self_grant_used(&self, _source: ObjectRef, _timestamp: u64) -> bool {
        false
    }
    fn self_grant_activation_used(
        &self,
        source: ObjectRef,
        timestamp: u64,
        definition: Card,
        ability: u16,
        actor: Player,
    ) -> bool {
        let rules = definition.activation(ability);
        let spent = self.projected_self_grant_used(source, timestamp)
            || self
                .game()
                .state
                .granted_exhaust_uses
                .as_deref()
                .into_iter()
                .flatten()
                .any(|row| {
                    row.source == source
                        && row.grantor == source
                        && row.origin == Some(timestamp)
                        && row.definition == definition
                        && row.ability == ability
                        && (rules.lifetime_use_limit() || row.turn == self.game().state.turn)
                });
        spent
            && (rules.guard.once_per_incarnation()
                || rules.once_per_turn
                || rules.exhaust && !exhaust::reuse_available(self, actor))
    }
    fn departed_source_subtypes(&self, source: ObjectRef) -> Option<(Card, GrantedSubtypes)> {
        self.game()
            .contributor_source_facts(source)
            .map(|facts| (facts.card, facts.granted_subtypes))
    }
    fn crew_saddle_subject_matches(
        &self,
        source: ObjectRef,
        subtype: &str,
        fallback: bool,
    ) -> bool {
        if self.reference(source.card) == source
            && self.object(source.card).zone == Zone::Battlefield
        {
            self.subtypes(source.card)
                .has(self.definition(source.card), subtype)
        } else {
            self.departed_source_subtypes(source)
                .map_or(fallback, |(card, subtypes)| subtypes.has(card, subtype))
        }
    }
    #[cfg(feature = "test-support")]
    fn crew_saddle_contribution(&self, card: CardId, subject: CardId, subtype: &str) -> i128 {
        let has_subtype = self
            .subtypes(subject)
            .has(self.definition(subject), subtype);
        let subject = crew::ContributorSubject::for_cost(subtype == "Mount", has_subtype);
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let (base, bonus) = crew::contribution_terms(self, &query, card, subject);
        base.checked_add(bonus)
            .capacity("individual crew/saddle quantity representation exhausted")
    }
    fn mana_activation_life_increase(&self, id: CardId) -> u64 {
        if self.object(id).zone != Zone::Battlefield {
            return 0;
        }
        let query = std::cell::OnceCell::new();
        self.definition(id)
            .static_ability_groups()
            .iter()
            .enumerate()
            .map(|(index, group)| {
                let amount: u64 = group
                    .fragments
                    .iter()
                    .filter_map(|fragment| match *fragment {
                        StaticAbilityFragment::SourceManaActivationAdditionalLife(amount) => {
                            Some(u64::from(amount))
                        }
                        _ => None,
                    })
                    .sum();
                if amount != 0
                    && query
                        .get_or_init(|| characteristic_query::CharacteristicQuery::in_world(self))
                        .continuous_group_available(self.reference(id), index, group)
                {
                    amount
                } else {
                    0
                }
            })
            .sum()
    }

    fn named_activation_generic_increase(&self, id: CardId) -> u32 {
        self.activation_generic_increase_for(self.object(id).controller, id, true, false)
    }

    fn activation_generic_increase_for(
        &self,
        actor: Player,
        id: CardId,
        mana_ability: bool,
        loyalty: bool,
    ) -> u32 {
        let walker =
            loyalty && self.object(id).zone == Zone::Battlefield && self.kinds(id) & 64 != 0;
        let query = std::cell::OnceCell::new();
        let active = self.game().state.active;
        let attached =
            ability_evaluation::attachment_costs(self).map_or(0, |costs| costs.activation(id));
        self.contributor_sources(|index| &index.activations.taxes)
            .fold(attached, |total, source| {
                #[cfg(feature = "test-support")]
                ACTIVATION_TAX_PROVIDER_ROWS
                    .set(ACTIVATION_TAX_PROVIDER_ROWS.get().saturating_add(1));
                let provider = self.object(source);
                if provider.zone != Zone::Battlefield {
                    return total;
                }
                // Most static providers have no name-dependent tax. In
                // particular a land-type choice never needs a name lookup.
                let named = || {
                    matches!(self.entry_value(self.reference(source)),
                    Some(EntryChoiceValue::CardName(chosen)) if self.rules_name_matches(id, chosen))
                };
                let opposing_walker = walker && self.object(id).controller != provider.controller;
                provider
                    .card
                    .static_fragments()
                    .fold(total, |total, fragment| {
                        use crate::cards::StaticAbilityFragment::*;
                        let amount = match *fragment {
                            OpponentPlaneswalkerLoyaltyActivationTax(amount) if opposing_walker => {
                                amount
                            }
                            OpponentNonmanaActivationTaxDuringOwnTurn(amount)
                                if !mana_ability
                                    && provider.controller == active
                                    && actor != active =>
                            {
                                amount
                            }
                            NamedActivationGenericIncrease(amount) if named() => amount,
                            NamedNonmanaActivationGenericIncrease(amount)
                                if !mana_ability && named() =>
                            {
                                amount
                            }
                            _ => return total,
                        };
                        if query
                            .get_or_init(|| {
                                characteristic_query::CharacteristicQuery::in_world(self)
                            })
                            .continuous_fragment_available(source, |candidate| {
                                std::ptr::eq(candidate, fragment)
                            })
                        {
                            total
                                .checked_add(amount)
                                .capacity("activation cost increase exhausted")
                        } else {
                            total
                        }
                    })
            })
    }
    fn battle_protector(&self, object: ObjectRef) -> Option<Player> {
        self.game().battle_protector(object)
    }
    /// A hypothetical entrant exists for its own types but not yet for devotion (CR 614.12).
    fn prospective_entrant(&self) -> Option<CardId> {
        None
    }
    fn object(&self, id: CardId) -> &Object;
    fn hand_card_counts(&self) -> [usize; 2] {
        ability_evaluation::hand_card_counts(self)
    }
    fn library_top_hidden_by_payment(&self, _owner: Player) -> bool {
        false
    }
    /// The immutable layer-one definition is materialized in both actual and
    /// speculative objects; physical identity lives separately while copying.
    fn definition(&self, id: CardId) -> Card {
        self.object(id).card
    }
    fn ability_origin(&self, id: CardId) -> Option<u64> {
        (self.object(id).zone == Zone::Battlefield)
            .then(|| self.game().copy_ability_origin(self.reference(id)))
            .flatten()
    }
    fn provided_origin(&self, object: ObjectRef) -> Option<u64> {
        self.game().copied_grant_origin(object)
    }
    #[inline]
    fn face_down(&self, id: CardId) -> bool {
        self.game().state.manifest.is_some() && self.game().is_face_down(self.reference(id))
    }
    fn temporary_copy_rows_state(&self) -> &temporary_copy::Rows {
        &self.game().state.temporary_copies
    }
    fn temporary_copy_view(&self, object: ObjectRef) -> Option<TemporaryCopyView> {
        ability_evaluation::temporary_copy_by_reference(self, object).map(temporary_copy::Row::view)
    }
    // Resolve the exact incarnation only if there is a copy to look up.
    #[inline]
    fn stored_recipe(&self, id: CardId) -> Option<CopyRecipe> {
        let game = self.game();
        game.state.copy_recipes.as_ref()?;
        game.copy_recipe(self.reference(id))
    }
    fn copy_rows_state(&self) -> &copies::Rows {
        &self.game().state.copy_recipes
    }
    fn static_source_candidates(&self) -> Vec<CardId> {
        let mut sources = self.static_sources().to_vec();
        if let Some(rows) = self.copy_rows_state() {
            let mut visited = linear::card_ids(&sources);
            for row in rows.iter() {
                let id = row.object.card;
                if self.reference(id) == row.object && visited.insert(id) {
                    sources.push(id);
                }
            }
        }
        sources
    }
    fn is_aura(&self, id: CardId) -> bool {
        self.kinds(id) & 32 != 0 && self.subtypes(id).has(self.definition(id), "Aura")
    }
    fn is_equipment(&self, id: CardId) -> bool {
        self.kinds(id) & 16 != 0 && self.subtypes(id).has(self.definition(id), "Equipment")
    }
    /// Frozen in damage and targeting facts, including the declared X of a stack spell.
    fn source_mana_value(&self, id: CardId) -> u64 {
        if self.object(id).zone == Zone::Stack
            && let Some(item) = self.game().effective_spell_packet(id)
            && item
                .source
                .is_some_and(|source| source.object == self.reference(id))
        {
            item.mana_value()
        } else {
            self.mana_value(id)
        }
    }
    fn mana_value(&self, id: CardId) -> u64 {
        let object = self.object(id);
        if object.zone == Zone::Exile && self.game().exiled_face_down(self.reference(id))
            || self.recipe(id).exceptions.has_no_mana_cost()
        {
            return 0;
        }
        if let Some(top) = self.recipe(id).merged_top {
            return top.fixed_mana_value();
        }
        if object.zone == Zone::Battlefield
            && self.temporary_copy_view(self.reference(id)).is_none()
            && let Some(entry) = ability_evaluation::meld_entry(self, self.reference(id))
                .filter(|entry| entry.combined == object.card)
        {
            return entry
                .front_cards
                .iter()
                .map(|card| card.fixed_mana_value())
                .sum();
        }
        if object.zone == Zone::Battlefield
            && let Some(room) = self.definition(id).room()
            && let Some(doors) = rooms::doors(self, id)
        {
            return doors.active_halves(room).map(Card::fixed_mana_value).sum();
        }
        if object.zone == Zone::Stack && object.card.room().is_some() {
            return self.game().effective_spell_card(id).fixed_mana_value();
        }
        let Some(front) = object.card.face_parent() else {
            return object.card.fixed_mana_value();
        };
        if !matches!(object.zone, Zone::Battlefield | Zone::Stack)
            || !front.transforming_double_face()
        {
            return object.card.fixed_mana_value();
        }
        if let Some(recipe) = self.stored_recipe(id) {
            return match recipe.face_structure() {
                copies::CopyFaces::Double {
                    front: copied_front,
                    back,
                    back_up: true,
                    ..
                } if copied_front == front && back == object.card => front.fixed_mana_value(),
                _ => 0,
            };
        }
        if self.temporary_copy_view(self.reference(id)).is_some() {
            0
        } else {
            front.fixed_mana_value()
        }
    }
    fn recipe(&self, id: CardId) -> CopyRecipe {
        self.stored_recipe(id)
            .unwrap_or_else(|| CopyRecipe::new(self.definition(id)))
    }
    fn is_transformed(&self, id: CardId) -> bool {
        // CR 701.27h. Use physical face structure, including the recipe of a
        // double-faced token. A copied back-face definition alone is insufficient.
        self.object(id).zone == Zone::Battlefield
            && matches!(
                self.recipe(id).face_structure(),
                copies::CopyFaces::Double { back_up: true, .. }
            )
            && !self.face_down(id)
            && !self.roles().is_some_and(|roles| {
                roles
                    .melded_permanents
                    .iter()
                    .any(|row| row.object == self.reference(id))
                    || roles.merged_permanent(self.reference(id)).is_some()
            })
    }
    fn copiable_name(&self, id: CardId) -> &'static str {
        let recipe = self.recipe(id);
        recipe
            .overrides
            .and_then(|value| value.name)
            .unwrap_or_else(|| recipe.top().name())
    }
    fn intrinsic_keywords(&self, id: CardId) -> Keywords {
        let recipe = self.recipe(id);
        let words = self.object(id).text_changes;
        let mut keywords = words.keywords(recipe.intrinsic_keywords());
        // Printed hexproof from a quality participates in layer six alongside
        // ordinary hexproof. Reading the printed fragment again after that
        // layer would resurrect an ability removed by a later effect.
        if self.object(id).zone == Zone::Battlefield {
            for group in recipe.definition.static_ability_groups() {
                for fragment in group.fragments {
                    let granted = match fragment {
                        StaticAbilityFragment::QualifiedHexproof(filter) => {
                            words.keywords(filter.hexproof_keyword())
                        }
                        // Like a printed keyword, this source-only ability is removed
                        // normally by layer six. A copied permanent has its own history.
                        StaticAbilityFragment::DelvedCreatureKeywords(mask) => self
                            .roles()
                            .map_or(Keywords::NONE, |roles| {
                                roles.delved_keywords(self.reference(id))
                            })
                            .intersection(*mask),
                        _ => continue,
                    };
                    if entry_modes::group_enabled(self, self.reference(id), group) {
                        keywords = keywords.union(granted);
                    }
                }
            }
        }
        keywords
    }
    fn copied_keywords(&self, id: CardId) -> Keywords {
        let recipe = self.recipe(id);
        let keywords = recipe
            .overrides
            .map_or(Keywords::NONE, |value| value.keywords);
        let keywords = self.object(id).text_changes.keywords(keywords);
        if recipe.exceptions.sacrifice_abilities != 0
            || recipe.exceptions.conditional_sacrifice_abilities != 0
        {
            keywords.union(Keywords::HASTE)
        } else {
            keywords
        }
    }
    fn copiable_legendary(&self, id: CardId) -> bool {
        let recipe = self.recipe(id);
        recipe
            .overrides
            .and_then(|value| value.legendary)
            .unwrap_or_else(|| recipe.top().is_legendary())
    }

    fn legendary(&self, id: CardId) -> bool {
        self.copiable_legendary(id) || characteristic_layers::grants_legendary(self, id)
    }
    fn historic(&self, id: CardId) -> bool {
        crate::cards::historic(
            self.kinds(id),
            || self.legendary(id),
            |subtype| self.subtypes(id).has(self.definition(id), subtype),
        )
    }
    fn snow(&self, id: CardId) -> bool {
        let recipe = self.recipe(id);
        if (recipe.top().is_snow() || recipe.exceptions.add_snow) && !self.face_down(id) {
            return true;
        }
        if self.object(id).zone != Zone::Battlefield || !self.has_attachment_sources() {
            return false;
        }
        // Type changes start before ability removal (CR 613.6). A layer-six
        // condition can read snow, so inspect the printed type group directly.
        let recipient = self.reference(id);
        let providers = self.contributor_providers();
        let candidates = providers.as_ref().map_or_else(
            || self.attachment_sources(),
            |index| index.attachments_for(recipient),
        );
        candidates.iter().any(|&source| {
            self.object(source).attached_to == Some(recipient)
                && self
                    .recipe(source)
                    .definition
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.first_layer == crate::cards::AbilityLayer::Type
                            && group
                                .fragments
                                .iter()
                                .any(|f| matches!(f, StaticAbilityFragment::AttachedSnow))
                            && entry_modes::group_enabled(self, self.reference(source), group)
                    })
                && self.attached(self.reference(source), id)
        })
    }
    fn intrinsic_mana_color(&self, id: CardId) -> Option<usize> {
        self.intrinsic_mana_color_with_layers(id, None)
    }
    fn intrinsic_mana_color_with_layers(
        &self,
        id: CardId,
        layers: Option<&ability_evaluation::AbilityEvaluation>,
    ) -> Option<usize> {
        let card = self.definition(id);
        if self.has_ability_removal() {
            let fresh;
            let evaluation = if let Some(layers) = layers {
                layers
            } else {
                fresh = ability_evaluation::evaluate_abilities(self);
                &fresh
            };
            let state = &evaluation.result.objects[id as usize];
            if !card.is_land() && state.printed_mana && card.mana_color().is_some() {
                return card.mana_color();
            }
            if let Some(color) = state
                .mana
                .iter()
                .filter(|grant| grant.subtype_derived)
                .find_map(|grant| match grant.production {
                    ManaProduction::Fixed(mana) => mana.iter().position(|amount| *amount != 0),
                    _ => None,
                })
            {
                return Some(color);
            }
            return if state.printed_mana
                && !(card.is_land() && card.printed_intrinsic_mana_colors().next().is_some())
            {
                card.mana_color()
            } else {
                None
            };
        }
        // The generated shortcut on a nonland (e.g. Llanowar Elves) is a
        // printed ability, independent of any types the object gains later.
        if !card.is_land() && card.mana_color().is_some() {
            return card.mana_color();
        }
        if self.kinds(id) & 2 != 0
            && let Some(color) = self.subtypes(id).basic_land_colors(card).next()
        {
            return Some(color);
        }
        if card.is_land() && card.printed_intrinsic_mana_colors().next().is_some() {
            None
        } else {
            card.mana_color()
        }
    }
    /// Sparse rows belong to this world, including virtual counter payments.
    fn named_counter_rows(&self) -> &[live_counters::NamedCounterRow] {
        self.game()
            .state
            .named_counters
            .as_ref()
            .map_or(&[], |rows| rows.as_slice())
    }
    fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        live_counters::in_world(self, &self.game().state.named_counters, id)
    }
    fn counter_count(&self, id: CardId, kind: CounterKind) -> u64 {
        self.counter_amounts(id).get(kind)
    }
    fn life(&self, player: Player) -> i128;
    fn unspent_mana(&self, player: Player) -> u128 {
        self.game().state.players[player.index()]
            .mana
            .into_iter()
            .map(u128::from)
            .sum()
    }
    fn life_gained_amount(&self, player: Player) -> u128 {
        self.game().state.players[player.index()].life_gained_this_turn
    }
    fn gained_life(&self, player: Player) -> bool {
        self.life_gained_amount(player) > 0
    }
    fn damage_turn(&self, player: Player) -> turn_facts::PlayerDamageTurn<'_> {
        self.game().damage_turn_facts(player)
    }
    fn player_damage_history(&self) -> &[PlayerDamageHistoryView] {
        self.game().damage_to_players_this_turn()
    }
    fn life_lost_amount(&self, player: Player) -> u128 {
        self.game().state.players[player.index()].life_lost_this_turn
    }
    fn lost_life(&self, player: Player) -> bool {
        self.life_lost_amount(player) > 0
    }
    fn attacking(&self, id: CardId) -> bool;
    /// The underlying row is shared with projections. Check projected
    /// membership and incarnation before using its defender.
    fn attacker_row(&self, id: CardId) -> Option<&Attacker> {
        ability_evaluation::attacker(self.game(), id)
    }
    /// Exact current combat subject in this actual or projected world.
    fn attacking_defender(&self, id: CardId) -> Option<CombatDefender> {
        if !self.attacking(id)
            || self.object(id).zone != Zone::Battlefield
            || self.reference(id) != self.game().object_ref(id)
        {
            return None;
        }
        self.attacker_row(id)?.defender
    }

    /// Effective string name in this actual or speculative object world.
    /// Name-changing effects belong here, before later characteristic layers.
    fn name(&self, id: CardId) -> &'static str {
        characteristic_layers::name(self, id)
    }
    fn graveyard_card_type_masks(&self) -> [u16; 2] {
        stat_values::graveyard_card_types_in_world(self).present
    }
    fn controlled_battlefield_name_count(&self, controller: Player, name: &'static str) -> usize {
        characteristic_layers::controlled_battlefield_name_count(self, controller, name)
    }
    fn rules_name_matches(&self, id: CardId, chosen: crate::CardName) -> bool {
        self.any_rules_name(id, |name| chosen.matches(name))
    }
    fn any_rules_name(&self, id: CardId, matches: impl Fn(&'static str) -> bool) -> bool {
        let current = self.name(id);
        if !matches!(self.object(id).zone, Zone::Battlefield | Zone::Stack)
            && current == self.definition(id).name()
            && let Some(names) = outside_names::names(self.definition(id))
        {
            return names.iter().copied().any(matches);
        }
        matches(current)
    }
    fn chosen_opposing_land_name_matches(&self, source: ObjectRef, id: CardId) -> bool {
        let provider = self.object(source.card);
        let recipient = self.object(id);
        provider.zone == Zone::Battlefield
            && self.reference(source.card) == source
            && recipient.zone == Zone::Battlefield
            && provider.controller != recipient.controller
            && matches!(
                self.entry_value(source),
                Some(EntryChoiceValue::CardName(name)) if self.rules_name_matches(id, name)
            )
    }
    fn colors(&self, id: CardId) -> u8 {
        characteristic_layers::colors(self, id)
    }

    fn visit_active_borrowed_uses(&self, record: &mut dyn FnMut(ObjectRef, u64)) {
        if let Some(rows) = &self.game().state.borrowed_uses {
            for row in rows.iter() {
                if row.lifetime || row.turn == self.game().state.turn {
                    record(row.source, row.slot);
                }
            }
        }
    }
    /// Activation-only permission: never grants the haste keyword or attack permission.
    fn activation_keywords(&self, id: CardId) -> Keywords {
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let keywords = query.keywords(id);
        let object = self.object(id);
        if object.zone != Zone::Battlefield
            || self.kinds(id) & 1 == 0
            || !object.summoning_sick
            || keywords.contains(Keywords::HASTE)
        {
            return keywords;
        }
        let grants = |f: &crate::cards::StaticAbilityFragment| {
            matches!(
                f,
                crate::cards::StaticAbilityFragment::ActivateControlledCreaturesAsHaste
            )
        };
        if self
            .contributor_sources(|index| &index.activations.haste)
            .any(|source| {
                let provider = self.object(source);
                provider.zone == Zone::Battlefield
                    && provider.controller == object.controller
                    && provider.card.static_fragments().any(grants)
                    && query.continuous_fragment_available(source, grants)
            })
        {
            keywords.union(Keywords::HASTE)
        } else {
            keywords
        }
    }
    fn source_loyalty_usage(&self, id: CardId, kinds: u16) -> LoyaltyUsage {
        let object = self.object(id);
        let mut usage = object.loyalty_usage;
        if object.zone == Zone::Battlefield {
            if kinds & crate::cards::PLANESWALKER_KIND != 0
                && (self
                    .game()
                    .player_cast_grants_view(object.controller.index())
                    .is_some_and(|grants| grants.controlled_planeswalker_loyalty_twice)
                    || ability_evaluation::controlled_planeswalker_loyalty_twice(
                        self,
                        object.controller,
                        || has_loyalty_activation_grant(self, object.controller),
                    ))
            {
                usage.enable_two(object.controller);
            }
            let twice = |fragment: &crate::cards::StaticAbilityFragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::SourceLoyaltyTwice
                )
            };
            if self.definition(id).static_fragments().any(twice)
                && characteristic_query::CharacteristicQuery::in_world(self)
                    .continuous_fragment_available(id, twice)
            {
                usage.enable_two(object.controller);
            }
        }
        usage
    }
    fn ignores_opposing_hexproof(&self, actor: Player) -> bool {
        cast_origins::has_fragment(self, actor, |fragment| {
            matches!(fragment, StaticAbilityFragment::IgnoreOpposingHexproof)
        })
    }
    fn opposing_creature_hexproof_and_ward_disabled(&self, id: CardId, actor: Player) -> bool {
        let recipient = self.object(id);
        if recipient.zone != Zone::Battlefield || recipient.controller == actor {
            return false;
        }
        let disables = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::OpposingCreatureHexproofAndWardDisabled
            )
        };
        self.static_sources().iter().any(|&source| {
            let provider = self.object(source);
            provider.zone == Zone::Battlefield
                && provider.controller == actor
                && provider.card.static_fragments().any(disables)
                && self.kinds(id) & 1 != 0
                && characteristic_query::CharacteristicQuery::in_world(self)
                    .continuous_fragment_available(source, disables)
        })
    }
    fn zone_move_prevented(&self, object: ObjectRef, requested: Zone) -> bool {
        #[cfg(feature = "test-support")]
        if zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|p| p.get() == Some(object)) {
            return true;
        }
        let target = self.object(object.card);
        if self.reference(object.card) != object
            || target.zone != Zone::Battlefield
            || requested != Zone::Graveyard
        {
            return false;
        }
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        self.static_sources().iter().any(|&source| {
            let provider = self.object(source);
            if provider.zone != Zone::Battlefield || provider.controller != target.controller {
                return false;
            }
            let fragment = |f: &crate::cards::StaticAbilityFragment| {
                matches!(
                    f,
                    crate::cards::StaticAbilityFragment::PreventControlledPermanentGraveyardMove
                )
            };
            let printed = provider.card.static_fragments().any(fragment)
                && query.continuous_fragment_available(source, fragment);
            #[cfg(feature = "test-support")]
            let synthetic = zone_replacements::TEST_PREVENT_PROVIDER
                .with(|p| p.get() == Some(self.reference(source)))
                && self.printed_abilities_available(source);
            #[cfg(not(feature = "test-support"))]
            let synthetic = false;
            printed || synthetic
        })
    }
    /// Whether a permanent can be sacrificed in this world, including projected
    /// source control and live layer-six suppression.
    fn sacrifice_prohibited(&self, id: CardId) -> bool {
        self.sacrifice_prohibited_with_query(id, None)
    }
    fn sacrifice_prohibited_with_query(
        &self,
        id: CardId,
        query: Option<&characteristic_query::CharacteristicQuery<'_, Self>>,
    ) -> bool {
        if self.object(id).zone != Zone::Battlefield {
            return true;
        }
        match query {
            Some(query) => query.sacrifice_is_prohibited(id),
            None => characteristic_query::CharacteristicQuery::in_world(self)
                .sacrifice_is_prohibited(id),
        }
    }
    /// Whether this permanent can pay a sacrifice cost of a spell or activation.
    fn sacrifice_payment_prohibited(&self, id: CardId) -> bool {
        self.sacrifice_payment_prohibited_with_query(id, None)
    }
    fn sacrifice_payment_prohibited_with_query(
        &self,
        id: CardId,
        query: Option<&characteristic_query::CharacteristicQuery<'_, Self>>,
    ) -> bool {
        if self.object(id).zone != Zone::Battlefield {
            return true;
        }
        match query {
            Some(query) => query.sacrifice_cost_is_prohibited(id),
            None => characteristic_query::CharacteristicQuery::in_world(self)
                .sacrifice_cost_is_prohibited(id),
        }
    }

    /// CR 304.4 and 307.4 use the face and characteristics that would enter.
    /// A manifest or a modal land can therefore enter with a different face.
    fn battlefield_entry_prohibited(
        &self,
        id: CardId,
        entering_kinds: u16,
        face_down: bool,
    ) -> bool {
        entering_kinds & (4 | 8) != 0 || self.direct_entry_prohibited_with_face(id, face_down)
    }
    fn exiles_uncast_creature_entries(&self) -> bool {
        self.uncast_creature_entry_exile_source().is_some()
    }
    fn uncast_creature_token_entry_exile_source(&self) -> Option<ObjectRef> {
        self.roles()
            .and_then(|rules| rules.uncast_creature_token_entry_exile)
    }
    fn uncast_creature_entry_exile_source(&self) -> Option<ObjectRef> {
        if let Some(source) = self.roles().and_then(|rules| {
            rules
                .uncast_creature_entry_exile
                .or(rules.uncast_creature_token_entry_exile)
        }) {
            return Some(source);
        }
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let matches = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::ExileUncastCreatureEntries)
        };
        self.static_sources()
            .iter()
            .copied()
            .find(|&source| {
                let object = self.object(source);
                object.zone == Zone::Battlefield
                    && object.card.static_fragments().any(matches)
                    && query.continuous_fragment_available(source, matches)
            })
            .map(|source| self.reference(source))
    }
    fn direct_entry_prohibited(&self, id: CardId) -> bool {
        self.direct_entry_prohibited_with_face(id, false)
    }

    fn direct_entry_prohibited_with_face(&self, id: CardId, face_down: bool) -> bool {
        let card = self.object(id);
        if !matches!(card.zone, Zone::Graveyard | Zone::Library) || !card.is_card() {
            return false;
        }
        // Manifest and cloak apply their face-down creature characteristics
        // before the move, even though the original zone stays unmodified.
        let kinds = if face_down { 1 } else { self.kinds(id) };
        if kinds & crate::cards::PERMANENT_KINDS == 0 {
            return false;
        }
        let prohibits = |fragment: &StaticAbilityFragment| match fragment {
            StaticAbilityFragment::GraveyardCreatureEntryProhibited => {
                card.zone == Zone::Graveyard && kinds & 1 != 0
            }
            StaticAbilityFragment::GraveyardPermanentEntryProhibited => {
                card.zone == Zone::Graveyard
            }
            StaticAbilityFragment::NonlandEntryFromGraveyardOrLibraryProhibited => kinds & 2 == 0,
            StaticAbilityFragment::CreatureEntryFromGraveyardOrLibraryProhibited => kinds & 1 != 0,
            _ => false,
        };
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        self.contributor_sources(|index| &index.entry_prohibitions)
            .any(|source| {
                let provider = self.object(source);
                provider.zone == Zone::Battlefield
                    && provider.card.static_fragments().any(prohibits)
                    && query.continuous_fragment_available(source, prohibits)
            })
    }
    /// A true prohibition is distinct from a replacement or prevention.
    fn graveyard_exile_prohibited(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Graveyard
            && self.object(id).is_card()
            && self.graveyard_exiles_prohibited()
    }
    /// The current prohibition covers every graveyard card in this world.
    fn graveyard_exiles_prohibited(&self) -> bool {
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        (0..self.game().state.objects.len()).any(|index| {
            let source = index as CardId;
            let provider = self.object(source);
            if provider.zone != Zone::Battlefield {
                return false;
            }
            let fragment = |f: &crate::cards::StaticAbilityFragment| {
                matches!(
                    f,
                    crate::cards::StaticAbilityFragment::GraveyardCardsCannotBeExiled
                )
            };
            let printed = provider.card.static_fragments().any(fragment)
                && query.continuous_fragment_available(source, fragment);
            #[cfg(feature = "test-support")]
            let synthetic = TEST_EXILE_PROHIBITOR.with(|p| p.get() == Some(self.reference(source)))
                && self.printed_abilities_available(source);
            #[cfg(not(feature = "test-support"))]
            let synthetic = false;
            printed || synthetic
        })
    }
    fn attached_nonmana_activation_prohibited(&self, id: CardId) -> bool {
        self.attachment_rule_applies(id, |f| {
            matches!(
                f,
                StaticAbilityFragment::AttachedNonmanaActivationsProhibited
            )
        })
    }
    fn attachment_rule_applies(
        &self,
        id: CardId,
        fragment: fn(&StaticAbilityFragment) -> bool,
    ) -> bool {
        let target = self.reference(id);
        self.object(id).zone == Zone::Battlefield
            && self.attachment_sources().iter().any(|&source| {
                let provider = self.object(source);
                provider.attached_to == Some(target)
                    && provider.card.static_fragments().any(fragment)
                    && self.attached(self.reference(source), id)
                    && characteristic_query::CharacteristicQuery::in_world(self)
                        .continuous_fragment_available(source, fragment)
            })
    }
    fn activation_prohibited(&self, actor: Player, id: CardId) -> bool {
        if self.entry_rows().is_some()
            && ability_evaluation::activation_locks(self).prohibits_all(self, id)
        {
            return true;
        }
        let target = self.object(id);
        if target.zone == Zone::Graveyard {
            return ability_evaluation::graveyard_activations_blocked(self);
        }
        (target.zone == Zone::Battlefield
            && self.contributor_sources(|index| &index.activations.prohibitions).any(|source| {
                let provider = self.object(source);
                if provider.zone != Zone::Battlefield {
                    return false;
                }
                provider.card.static_fragments().any(|fragment| {
                        let prohibited = match *fragment {
                        crate::cards::StaticAbilityFragment::ActivatedPermanentKindsProhibited(
                            kinds,
                        ) => self.kinds(id) & kinds != 0,
                        crate::cards::StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(kinds) => {
                            provider.controller != target.controller && self.kinds(id) & kinds != 0
                        }
                        crate::cards::StaticAbilityFragment::AttachedActivationsProhibited => {
                            provider.attached_to == Some(self.reference(id))
                                && self.attached(self.reference(source), id)
                        }
                        crate::cards::StaticAbilityFragment::EntryChosenPermanentActivationsProhibited => {
                            self.entry_value(self.reference(source)) == Some(EntryChoiceValue::Object(self.reference(id)))
                        }
                        _ => false,
                    };
                        prohibited
                            && characteristic_query::CharacteristicQuery::in_world(self)
                                .continuous_fragment_available(source, |found| {
                                    std::ptr::eq(found, fragment)
                                })
                    })
            }))
            || (target.zone == Zone::Battlefield
                && self.roles().is_some_and(|roles| {
                    roles.source_linked_effects.iter().any(|row| {
                        matches!(row.kind, SourceLinkedEffectKind::PreventActivationsUntilUntapped
                            | SourceLinkedEffectKind::PreventActivationsUntilNextTurn
                            | SourceLinkedEffectKind::PreventActivationsUntilCleanup)
                            && row.recipient == self.reference(id)
                            && source_linked_effects::active(self, row)
                    })
                }))
            || target.zone == Zone::Battlefield
                && self.kinds(id) & (1 | 16 | 32) != 0
                && self.contributor_sources(|index| &index.activations.turn_restrictions).any(|source| {
                    let provider = self.object(source);
                    provider.zone == Zone::Battlefield
                        && provider.controller == self.game().state.active
                        && provider.controller != actor
                        && provider.card.static_cast_restriction() & 2 != 0
                        && self.printed_abilities_available(source)
                })
    }
    fn harnessed(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && self
                .roles()
                .is_some_and(|state| state.harnessed.contains(&self.reference(id)))
    }
    fn is_token(&self, id: CardId) -> bool {
        self.object(id).is_token()
    }

    fn counter_placements_this_turn(&self) -> &counter_placement_history::Rows {
        &self.game().state.counter_placement_history
    }
    fn plus_one_placed_this_turn(&self, object: ObjectRef, player: Player) -> bool {
        counter_placement_history::plus_one_placed(
            self.counter_placements_this_turn(),
            object,
            player,
        )
    }
    fn placement_history_recipient(
        &self,
        source: ObjectRef,
        filter: CountFilter,
        id: CardId,
    ) -> bool {
        let controller = self.object(source.card).controller;
        self.plus_one_placed_this_turn(self.reference(id), controller)
            && Game::count_object_matches(
                filter,
                source,
                controller,
                id,
                self.object(id),
                &|id| self.subtypes(id),
                &|id, _| self.kinds(id),
            )
    }
    fn placement_history_keywords(&self, id: CardId) -> Keywords {
        let object = self.object(id);
        if object.zone != Zone::Battlefield
            || !self.plus_one_placed_this_turn(self.reference(id), object.controller)
        {
            return Keywords::NONE;
        }
        object
            .card
            .static_fragments()
            .fold(Keywords::NONE, |keywords, fragment| {
                if let crate::cards::StaticAbilityFragment::SourcePlusOnePlacedKeywords(grant) =
                    *fragment
                {
                    keywords.union(grant)
                } else {
                    keywords
                }
            })
    }

    fn any_creature_has_counter(&self, counter: CounterKind) -> bool {
        ability_evaluation::any_creature_has_counter(self, counter)
    }

    fn additional_creature_keywords(&self, id: CardId) -> Keywords {
        let object = self.object(id);
        if object.zone != Zone::Battlefield {
            return Keywords::NONE;
        }
        let mut result = Keywords::NONE;
        for group in object.card.static_ability_groups() {
            for fragment in group.fragments {
                if let StaticAbilityFragment::SourceAdditionalCreature { keywords, .. } = *fragment
                    && entry_modes::group_enabled(self, self.reference(id), group)
                {
                    result = result.union(keywords);
                }
            }
        }
        result
    }

    fn counter_subtype_keywords(&self, id: CardId) -> Keywords {
        let object = self.object(id);
        if object.zone != Zone::Battlefield {
            return Keywords::NONE;
        }
        let creature = self.kinds(id) & 1 != 0;
        let mut result = Keywords::NONE;
        for fragment in object.card.static_fragments() {
            if let crate::cards::StaticAbilityFragment::SourceCounterSubtype {
                kind,
                minimum,
                keywords,
                ..
            } = *fragment
                && creature
                && self.counter_count(id, kind) >= minimum
            {
                result = result.union(keywords);
            }
            if let crate::cards::StaticAbilityFragment::SourceCounterCreature {
                own_turn,
                kind,
                minimum,
                keywords,
                ..
            } = *fragment
                && (!own_turn || object.controller == self.game().state.active)
                && self.counter_count(id, kind) >= minimum
            {
                result = result.union(keywords);
            }
        }
        result
    }

    fn controlled_creature_trigger_applies(
        &self,
        source: ObjectRef,
        id: CardId,
        other: bool,
        nontoken: bool,
    ) -> bool {
        let target = self.object(id);
        target.zone == Zone::Battlefield
            && target.controller == self.object(source.card).controller
            && self.kinds(id) & 1 != 0
            && (!other || self.reference(id) != source)
            && (!nontoken || !self.is_token(id))
    }
    fn controlled_trigger_ability(
        &self,
        source: ObjectRef,
        id: CardId,
        fragment: StaticAbilityFragment,
    ) -> Option<u16> {
        match fragment {
            StaticAbilityFragment::OpposingCreatureTargetTrigger { ability } => {
                let target = self.object(id);
                (target.zone == Zone::Battlefield
                    && target.controller != self.object(source.card).controller
                    && self.kinds(id) & crate::cards::CREATURE_KIND != 0)
                    .then_some(ability)
            }
            StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability } => {
                let target = self.object(id);
                (target.zone == Zone::Battlefield
                    && target.owner == self.object(source.card).controller
                    && self.game().is_commander(target.owner, self.reference(id))
                    && self.kinds(id) & 1 != 0)
                    .then_some(ability)
            }
            StaticAbilityFragment::ControlledCreatureTrigger {
                ability,
                other,
                nontoken,
            } => self
                .controlled_creature_trigger_applies(source, id, other, nontoken)
                .then_some(ability),
            StaticAbilityFragment::OtherEnchantmentStepTrigger(ability) => (self.reference(id)
                != source
                && self.object(id).zone == Zone::Battlefield
                && self.kinds(id) & 32 != 0)
                .then_some(ability),
            StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability } => self
                .controlled_creature_trigger_applies(source, id, false, false)
                .then_some(())
                .filter(|_| self.kinds(id) & 16 != 0)
                .map(|_| ability),
            StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { colors, ability } => {
                (self.controlled_creature_trigger_applies(source, id, true, false)
                    && self.colors(id) & self.object(source.card).text_changes.colors(colors) != 0)
                    .then_some(ability)
            }
            StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger { subtype, ability }
            | StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger { subtype, ability } => {
                (self.controlled_creature_trigger_applies(source, id, false, false)
                    && self.subtypes(id).has(self.definition(id), subtype))
                .then_some(ability)
            }
            StaticAbilityFragment::ControlledSubtypeCastTrigger {
                ability,
                other,
                subtype,
            } => {
                let target = self.object(id);
                (target.zone == Zone::Battlefield
                    && target.controller == self.object(source.card).controller
                    && (!other || self.reference(id) != source)
                    && self.subtypes(id).has(self.definition(id), subtype))
                .then_some(ability)
            }
            _ => None,
        }
    }
    fn controlled_multicolored_creature(&self, source: ObjectRef, id: CardId) -> bool {
        let target = self.object(id);
        target.zone == Zone::Battlefield
            && target.controller == self.object(source.card).controller
            && self.kinds(id) & 1 != 0
            && self.colors(id).count_ones() >= 2
    }
    fn other_controlled_legendary_creature(&self, source: ObjectRef, id: CardId) -> bool {
        let target = self.object(id);
        target.zone == Zone::Battlefield
            && target.controller == self.object(source.card).controller
            && self.reference(id) != source
            && self.kinds(id) & 1 != 0
            && self.legendary(id)
    }
    fn other_tapped_legendary_creature_applies(
        &self,
        source: ObjectRef,
        id: CardId,
        condition: StatValue,
    ) -> bool {
        self.object(id).tapped
            && self.other_controlled_legendary_creature(source, id)
            && self.value(condition, source.card) != 0
    }
    fn controlled_attacker_without_subtype(
        &self,
        source: ObjectRef,
        id: CardId,
        subtype: &str,
    ) -> bool {
        let target = self.object(id);
        target.zone == Zone::Battlefield
            && target.controller == self.object(source.card).controller
            && self.attacking(id)
            && self.kinds(id) & 1 != 0
            && !self.subtypes(id).has(self.definition(id), subtype)
    }
    fn death_baron_applies(&self, source: ObjectRef, id: CardId) -> bool {
        let target = self.object(id);
        if target.zone != Zone::Battlefield
            || target.controller != self.object(source.card).controller
        {
            return false;
        }
        let subtypes = self.subtypes(id);
        let definition = self.definition(id);
        subtypes.has(definition, "Skeleton")
            || self.reference(id) != source && subtypes.has(definition, "Zombie")
    }
    fn chosen_controlled_planeswalker(&self, source: ObjectRef, id: CardId) -> bool {
        let provider = self.object(source.card);
        let subject = self.object(id);
        provider.zone == Zone::Battlefield
            && self.reference(source.card) == source
            && subject.zone == Zone::Battlefield
            && subject.controller == provider.controller
            && self.kinds(id) & 64 != 0
            && matches!(
                self.entry_value(source),
                Some(EntryChoiceValue::PlaneswalkerType(kind))
                    if self.subtypes(id).has(self.definition(id), kind.name())
            )
    }

    fn has_ability_removal(&self) -> bool {
        ability_evaluation::has_ability_removal(self, || {
            self.has_ability_removal_except_chosen_land_types()
                || self.static_sources().iter().any(|&id| {
                    self.object(id).zone == Zone::Battlefield
                        && self.object(id).card.static_fragments().any(|fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::ChosenBasicLandType
                            )
                        })
                        && matches!(
                            self.entry_value(self.reference(id)),
                            Some(EntryChoiceValue::BasicLandType(_))
                        )
                })
        })
    }

    /// A land's own entry choice lasts for its incarnation. A query that
    /// counts that land separately may still need to exclude all other
    /// effects that can suppress abilities, including global land setters.
    fn has_ability_removal_except_chosen_land_types(&self) -> bool {
        subtypes::nonbasic_land_type_setters(self).next().is_some()
            || self.roles().is_some_and(|state| {
                state
                    .resolved_ability_modifications
                    .iter()
                    .any(|row| return_ability_modification::active(self, row))
                    || state.source_linked_effects.iter().any(|row| {
                        row.kind.removes_abilities() && source_linked_effects::active(self, row)
                    })
                    || state
                        .basic_land_types
                        .iter()
                        .any(|row| row.replaces_printed(self))
                    || !state.ability_removal_sources.is_empty()
                        && ability_evaluation::named_land_effects(self).any_removal()
            })
    }
    #[cfg(feature = "test-support")]
    fn protected_from_subtype(
        &self,
        target: CardId,
        source_has_subtype: impl FnMut(&str) -> bool,
    ) -> bool {
        self.protections_from_source(target, || None, source_has_subtype)
            .subtype
    }

    /// Absence of a choice (for example, copying the ability after entry)
    /// grants no protection. The number belongs to this ability acquisition.
    fn protection_exception(&self, target: CardId) -> Option<u64> {
        if self.entry_values().is_empty() {
            return None;
        }
        let object = self.reference(target);
        let Some(EntryChoiceValue::Number(number)) = self.entry_value(object) else {
            return None;
        };
        let protected = self
            .definition(target)
            .static_ability_groups()
            .iter()
            .enumerate()
            .any(|(index, group)| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ProtectionExceptChosenManaValue
                    )
                }) && characteristic_query::CharacteristicQuery::in_world(self)
                    .continuous_group_available(object, index, group)
            });
        protected.then_some(u64::from(number))
    }

    fn protections_from_source(
        &self,
        target: CardId,
        source: impl FnOnce() -> Option<(u8, u16, Player)>,
        mut source_has_subtype: impl FnMut(&str) -> bool,
    ) -> ProtectionMatches {
        use crate::cards::ProtectionQuality;
        use ability_order::SourceProtection;
        let source = std::cell::LazyCell::new(source);
        let mut matches_source_rule = |rule| match rule {
            SourceProtection::EachColorPreservingAuras => {
                source.is_some_and(|(colors, _, _)| colors != 0)
            }
            SourceProtection::Any(subtype) => source_has_subtype(subtype),
            SourceProtection::Creature(subtype) => {
                source_has_subtype(subtype) && source.is_some_and(|(_, kinds, _)| kinds & 1 != 0)
            }
            SourceProtection::Quality(quality) => {
                source.is_some_and(|(colors, kinds, controller)| match quality {
                    ProtectionQuality::Artifacts => kinds & 16 != 0,
                    ProtectionQuality::Enchantments => kinds & 32 != 0,
                    ProtectionQuality::Instants => kinds & crate::cards::INSTANT_KIND != 0,
                    ProtectionQuality::Monocolored => colors.count_ones() == 1,
                    ProtectionQuality::Creatures => kinds & crate::cards::CREATURE_KIND != 0,
                    ProtectionQuality::OpposingCreatures => {
                        kinds & 1 != 0 && controller != self.object(target).controller
                    }
                    ProtectionQuality::NonHumanCreatures => {
                        kinds & 1 != 0 && !source_has_subtype("Human")
                    }
                })
            }
        };
        let query =
            std::cell::LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(self));
        let recipient = self.reference(target);
        let mut found = ProtectionMatches::default();
        for (index, group) in self
            .definition(target)
            .static_ability_groups()
            .iter()
            .enumerate()
        {
            for rule in group
                .fragments
                .iter()
                .filter_map(SourceProtection::from_fragment)
            {
                if matches_source_rule(rule)
                    && query.continuous_group_available(recipient, index, group)
                {
                    found.add(rule);
                }
            }
        }
        for (timestamp, quality) in ability_evaluation::protection_grants(self, recipient) {
            if matches_source_rule(SourceProtection::Quality(quality))
                && query.self_grant_available(recipient, timestamp)
            {
                found.add(SourceProtection::Quality(quality));
            }
        }
        // Avoid visiting every unrelated protection Aura for each candidate target.
        let providers = self.contributor_providers();
        let (global, attachments) = match &providers {
            Some(index) => (
                legality_work::rows(&index.protections),
                index.protection_attachments_for(recipient),
            ),
            None => (self.static_sources(), &[][..]),
        };
        let possible_grant = global.iter().chain(attachments).any(|&id| {
            let object = self.object(id);
            object.zone == Zone::Battlefield
                && self
                    .definition(id)
                    .static_fragments()
                    .any(|fragment| match fragment {
                        StaticAbilityFragment::AttachmentProtectionFromSubtype(subtype) => {
                            object.attached_to == Some(recipient)
                                && matches_source_rule(SourceProtection::Any(subtype))
                        }
                        StaticAbilityFragment::AttachmentColorProtectionPreservingAuras => {
                            object.attached_to == Some(recipient)
                                && matches_source_rule(SourceProtection::EachColorPreservingAuras)
                        }
                        StaticAbilityFragment::OtherControlledSubtypeProtection {
                            subtype,
                            from,
                        } => {
                            id != target
                                && object.controller == self.object(target).controller
                                && matches_source_rule(SourceProtection::Any(from))
                                && self.subtypes(target).has(self.definition(target), subtype)
                        }
                        _ => false,
                    })
        });
        let linked = self.game().state.linked_choices.as_ref().is_some_and(|state| {
                    state.links.iter().any(|link| {
                        let source = link.source;
                        self.reference(source.card) == source
                            && self.object(source.card).zone == Zone::Battlefield
                            && (source.card == target || self.object(source.card).attached_to == Some(self.reference(target)))
                            && self.definition(source.card).static_fragments().any(|fragment| {
                                    matches!(fragment, StaticAbilityFragment::AttachedLinkedExileKeywords(mask) | StaticAbilityFragment::LinkedExileKeywords(mask) if mask.contains(Keywords::PROTECTION_ABILITIES))
                                })
                    })
                });
        if possible_grant || linked {
            query.visit_granted_protections(target, |rule| {
                if matches_source_rule(rule) {
                    found.add(rule);
                }
            });
        }
        found
    }
    fn fragment_available(
        &self,
        id: CardId,
        matches: impl Fn(&crate::cards::StaticAbilityFragment) -> bool,
    ) -> bool {
        if self.object(id).zone != Zone::Battlefield {
            return true;
        }
        let evaluation = ability_evaluation::evaluate_if_needed(self);
        if evaluation.is_none() && !self.definition(id).has_conditional_static_groups() {
            return true;
        }
        self.object(id)
            .card
            .static_ability_groups()
            .iter()
            .enumerate()
            .any(|(index, group)| {
                group.fragments.iter().any(&matches)
                    && entry_modes::group_enabled(self, self.reference(id), group)
                    && evaluation.as_ref().is_none_or(|evaluation| {
                        evaluation.group_available(self.reference(id), index)
                    })
            })
    }
    fn printed_abilities_available(&self, id: CardId) -> bool {
        if self.roles().is_some_and(|state| {
            state
                .basic_land_types
                .iter()
                .any(|row| row.recipient.card == id && row.replaces_printed(self))
        }) {
            return false;
        }
        if self.object(id).zone == Zone::Battlefield
            && !self.object(id).card.is_basic_land()
            && subtypes::nonbasic_land_type_setters(self).next().is_some()
            && self.kinds(id) & 2 != 0
        {
            return false;
        }
        if self.object(id).zone == Zone::Battlefield
            && self.object(id).card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::ChosenBasicLandType
                )
            })
            && matches!(
                self.entry_value(self.reference(id)),
                Some(EntryChoiceValue::BasicLandType(_))
            )
        {
            return ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
                .printed;
        }
        if self.roles().is_some_and(|state| {
            state.resolved_ability_modifications.iter().any(|row| {
                row.recipient == self.reference(id)
                    && return_ability_modification::active(self, row)
            }) || state.source_linked_effects.iter().any(|row| {
                row.recipient == self.reference(id)
                    && row.kind.removes_abilities()
                    && source_linked_effects::active(self, row)
            })
        }) {
            return ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
                .printed;
        }
        if characteristic_layers::loyalty_creature_applications(self, id)
            .next()
            .is_some()
        {
            return ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
                .printed;
        }
        // Unrelated removal sources need no whole-world layer-six evaluation.
        // Keep the evaluator for attachments: a competing effect may blank them.
        if self
            .roles()
            .is_none_or(|state| state.ability_removal_sources.is_empty())
        {
            return true;
        }
        let recipient = self.reference(id);
        let named = ability_evaluation::named_land_effects(self);
        let object = self.object(id);
        let opposing_name = object.zone == Zone::Battlefield
            && named.has_names(object.controller)
            && named.matches(object.controller, self.name(id))
            && self.kinds(id) & 2 != 0;
        let removable = opposing_name
            || object.zone == Zone::Battlefield
                && named.removes_enchanted_player_creatures(object.controller)
                && self.kinds(id) & 1 != 0
            || object.zone == Zone::Battlefield
                && named.has_land_nonmana_candidate()
                && self.kinds(id) & 2 != 0
            || named.other_removers().iter().any(|&source| {
                self.attachment_link(source, recipient)
                    || self
                        .definition(source.card)
                        .static_fragments()
                        .any(|fragment| {
                            matches!(fragment, StaticAbilityFragment::RemoveLiveAbilities(effect)
                            if self.live_applies(source, effect, id))
                        })
            });
        !removable
            || ability_evaluation::evaluate_abilities(self).result.objects[id as usize].printed
    }

    fn printed_mana_abilities_available(&self, id: CardId) -> bool {
        ability_evaluation::during_visit(self, || {
            self.printed_abilities_available(id)
                || ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
                    .printed_mana
        })
    }

    fn reference(&self, id: CardId) -> ObjectRef {
        ObjectRef {
            card: id,
            generation: self.object(id).generation,
        }
    }
    fn suspected(&self, id: CardId) -> bool {
        self.game().suspected_reference(self.reference(id))
            && self.object(id).zone == Zone::Battlefield
    }
    fn kinds(&self, id: CardId) -> u16 {
        characteristic_layers::kinds(self, id, self.object(id))
    }
    fn subtypes(&self, id: CardId) -> GrantedSubtypes {
        subtypes::in_world(self, id)
    }
    fn matches_sacrifice_subtypes(&self, id: CardId, card: Card, filter: SacrificeFilter) -> bool {
        let subtypes = std::cell::LazyCell::new(|| self.subtypes(id));
        filter.matches_subtypes(|subtype| subtypes.has(card, subtype))
    }
    fn celebrating(&self, player: Player) -> bool {
        self.game().state.players[player.index()].nonland_permanents_entered_this_turn >= 2
    }
    fn value(&self, value: StatValue, source: CardId) -> i128 {
        self.game().stat_value_in_world(
            self,
            value,
            self.reference(source),
            self.object(source).controller,
        )
    }
    fn entered_this_turn(&self, source: ObjectRef) -> bool {
        self.entry_controller_this_turn(source).is_some()
    }
    fn lands_entered_this_turn(&self, player: Player) -> u64 {
        self.game().state.players[player.index()].lands_entered_this_turn
    }
    fn entry_controller_this_turn(&self, source: ObjectRef) -> Option<Player> {
        self.game().entry_controller_this_turn(source)
    }
    fn another_permanent_of_subtype_entered(
        &self,
        player: Player,
        source: ObjectRef,
        subtype: &str,
    ) -> bool {
        self.game()
            .another_permanent_of_subtype_entered(player, source, subtype)
    }
    /// Basic is a supertype; a basic land type alone is insufficient.
    /// Read this world so virtual departures and control changes take effect.
    fn controls_basic_land(&self, player: Player) -> bool {
        self.game().state.objects.iter().enumerate().any(|(id, _)| {
            let object = self.object(id as CardId);
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.card.is_basic_land()
                && self.kinds(id as CardId) & 2 != 0
        })
    }
    fn own_turn_source_or_controlled_creature_kind(
        &self,
        source: ObjectRef,
        id: CardId,
        kinds: u16,
    ) -> bool {
        let provider = self.object(source.card);
        let target = self.object(id);
        provider.zone == Zone::Battlefield
            && self.reference(source.card) == source
            && provider.controller == self.game().state.active
            && target.zone == Zone::Battlefield
            && (id == source.card
                || (target.controller == provider.controller && {
                    let current = self.kinds(id);
                    current & 1 != 0 && current & kinds != 0
                }))
    }
    fn controls_any_permanent_matching(
        &self,
        controller: Player,
        filters: &[crate::cards::ControlledPermanentFilter],
    ) -> bool {
        (0..self.game().state.objects.len()).any(|id| {
            filters
                .iter()
                .any(|&filter| self.controlled_permanent_matches(id as CardId, controller, filter))
        })
    }
    fn controlled_permanent_matches(
        &self,
        id: CardId,
        controller: Player,
        filter: crate::cards::ControlledPermanentFilter,
    ) -> bool {
        let object = self.object(id);
        object.zone == Zone::Battlefield
            && object.controller == controller
            && (filter.all_kinds == 0 || self.kinds(id) & filter.all_kinds == filter.all_kinds)
            && (!filter.legendary || self.legendary(id))
            && filter
                .subtype
                .is_none_or(|subtype| self.subtypes(id).has(self.definition(id), subtype))
    }

    fn controlled_transformed_matches(
        &self,
        source: ObjectRef,
        recipient: CardId,
        other: bool,
    ) -> bool {
        let provider = self.object(source.card);
        provider.zone == Zone::Battlefield
            && self.reference(source.card) == source
            && (!other || recipient != source.card)
            && self.object(recipient).controller == provider.controller
            && self.is_transformed(recipient)
    }

    fn conditional_ward_ability(
        &self,
        source: ObjectRef,
        id: CardId,
        fragment: crate::cards::StaticAbilityFragment,
    ) -> Option<u16> {
        use crate::cards::StaticAbilityFragment;
        let provider = self.object(source.card);
        if !(provider.zone == Zone::Battlefield
            || provider.zone == Zone::Command && provider.card.is_emblem())
            || self.reference(source.card) != source
        {
            return None;
        }
        match fragment {
            StaticAbilityFragment::SourceConditionalWard { condition, ability }
                if self.reference(id) == source && self.value(condition, source.card) != 0 =>
            {
                Some(ability)
            }
            StaticAbilityFragment::ConditionalWard {
                condition,
                filter,
                ability,
            } if self.value(condition, source.card) != 0
                && Game::count_object_matches(
                    filter,
                    source,
                    provider.controller,
                    id,
                    self.object(id),
                    &|id| self.subtypes(id),
                    &|id, _| self.kinds(id),
                ) =>
            {
                Some(ability)
            }
            StaticAbilityFragment::ControlledPermanentWard {
                filter,
                other,
                ability,
            } if (!other || self.reference(id) != source)
                && self.controlled_permanent_matches(id, provider.controller, filter) =>
            {
                Some(ability)
            }
            StaticAbilityFragment::CounterBearingPermanentWard { condition, ability }
                if self.object(id).zone == Zone::Battlefield
                    && self.object(id).controller == provider.controller
                    && self.counter_amounts(id).has_any()
                    && self.value(condition, source.card) != 0 =>
            {
                Some(ability)
            }
            _ => None,
        }
    }
    fn static_tap_mana(
        &self,
        source: ObjectRef,
        id: CardId,
        fragment: crate::cards::StaticAbilityFragment,
        creature_types: Option<GrantedSubtypes>,
    ) -> Option<ManaProduction> {
        use crate::cards::{ManaRecipients, StaticAbilityFragment};
        let StaticAbilityFragment::TapMana {
            recipients,
            condition,
            production,
        } = fragment
        else {
            return None;
        };
        let provider = self.object(source.card);
        let target = self.object(id);
        if provider.zone != Zone::Battlefield
            || self.reference(source.card) != source
            || target.zone != Zone::Battlefield
        {
            return None;
        }
        let own = provider.controller == target.controller;
        let qualifies = match recipients {
            ManaRecipients::Source => id == source.card,
            ManaRecipients::NamedLands => {
                matches!(
                    self.entry_value(source),
                    Some(EntryChoiceValue::CardName(name)) if name.matches(self.name(id))
                ) && self.kinds(id) & 2 != 0
            }
            ManaRecipients::OpposingNamedLands => {
                self.chosen_opposing_land_name_matches(source, id) && self.kinds(id) & 2 != 0
            }
            ManaRecipients::OtherControlled => own && id != source.card,
            ManaRecipients::OtherControlledLegendaryCreatures => {
                self.other_controlled_legendary_creature(source, id)
            }
            ManaRecipients::Controlled(kinds) => own && self.kinds(id) & kinds != 0,
            ManaRecipients::ControlledCreaturesWithCounter(counter) => {
                own && self.kinds(id) & 1 != 0 && {
                    let counters = self.counter_amounts(id);
                    counter.map_or_else(|| counters.has_any(), |kind| counters.get(kind) != 0)
                }
            }
            ManaRecipients::ControlledTokens(kinds) => {
                own && target.is_token() && self.kinds(id) & kinds != 0
            }
            ManaRecipients::ControlledSubtype(subtype) => {
                own && self.subtypes(id).has(target.card, subtype)
            }
            ManaRecipients::ControlledKindAndSubtype { kinds, subtype } => {
                own && match (kinds, creature_types) {
                    (crate::cards::CREATURE_KIND, Some(types)) => {
                        types.has(self.definition(id), subtype)
                    }
                    _ => {
                        self.kinds(id) & kinds != 0
                            && self.subtypes(id).has(self.definition(id), subtype)
                    }
                }
            }
            ManaRecipients::ControlledKindOrSubtype { kinds, subtype } => {
                own && (self.kinds(id) & kinds != 0
                    || self.subtypes(id).has(self.definition(id), subtype))
            }
        };
        (qualifies && condition.is_none_or(|check| self.value(check, source.card) != 0))
            .then_some(production)
    }
    fn granted_mana_templates(&self, id: CardId) -> Vec<(ability_order::GrantedAbilityKey, u16)> {
        use crate::cards::StaticAbilityFragment;
        let recipient = self.object(id);
        if recipient.zone != Zone::Battlefield {
            return Vec::new();
        }
        let mut subtypes = None;
        let potential = self
            .contributor_sources(|index| &index.activations.mana_templates)
            .any(|provider| {
                let source = self.object(provider);
                let definition = self.definition(provider);
                (source.zone == Zone::Battlefield
                    || source.zone == Zone::Command && source.card.is_emblem())
                    && definition.static_fragments().any(|fragment| {
                        (source.controller == recipient.controller
                            || matches!(
                                fragment,
                                StaticAbilityFragment::SubtypeActivation {
                                    controlled_only: false,
                                    ..
                                }
                            ))
                            && fragment
                                .controlled_subtype_mana_template(definition, provider != id)
                                .is_some_and(|(subtype, _)| {
                                    subtypes.get_or_insert_with(|| self.subtypes(id)).has(
                                        self.definition(id),
                                        source.text_changes.subtype(subtype),
                                    )
                                })
                    })
            });
        if !potential {
            if !self.has_attachment_sources() {
                return Vec::new();
            }
            let target = self.reference(id);
            let providers = self.contributor_providers();
            let attachments = providers.as_ref().map_or_else(
                || self.attachment_sources(),
                |index| index.attachments_for(target),
            );
            if !attachments.iter().any(|&provider| {
                self.attachment_link(self.reference(provider), target)
                    && self
                        .definition(provider)
                        .static_fragments()
                        .any(|fragment| {
                            matches!(fragment, StaticAbilityFragment::AttachmentManaActivation(_))
                        })
            }) {
                return Vec::new();
            }
        }
        ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
            .grants
            .iter()
            .filter_map(|&grant| {
                let ability_order::GrantedAbilityKind::ActivatedTemplate(index) = grant.kind else {
                    return None;
                };
                grant
                    .granting_card
                    .granted_mana_template(Some(index))
                    .then_some((grant, index))
            })
            .collect()
    }
    /// Availability of an exact immutable activation template granted to its
    /// own source. This is not a printed-ability permission or a flattened tap
    /// mana grant: the activation retains its slot, costs and use identity.
    fn source_activation_template_available(&self, id: CardId, index: u16) -> bool {
        let object = self.object(id);
        let Some(ability) = object.card.activations().get(usize::from(index)) else {
            return false;
        };
        if object.zone != ability.source_zone()
            || !object.card.static_fragments().any(|fragment| matches!(fragment,
                    crate::cards::StaticAbilityFragment::SourceMaxSpeedActivation(slot) | crate::cards::StaticAbilityFragment::SourceConditionalActivation { ability:slot,.. } | crate::cards::StaticAbilityFragment::SourceEntryModeActivation { ability: slot, .. } | crate::cards::StaticAbilityFragment::SourceCelebrationCreatureForm { activation: slot, .. } if *slot == index))
        {
            return false;
        }
        let controller = if object.zone == Zone::Battlefield {
            object.controller
        } else {
            object.owner
        };
        let eligible = object.card.static_ability_groups().iter().any(|group| {
            entry_modes::group_enabled(self, self.reference(id), group)
                && group.fragments.iter().any(|fragment| match *fragment {
                    crate::cards::StaticAbilityFragment::SourceCelebrationCreatureForm {
                        activation,
                        ..
                    } => activation == index && self.celebrating(controller),
                    crate::cards::StaticAbilityFragment::SourceConditionalActivation {
                        ability,
                        condition,
                    } => ability == index && self.value(condition, id) != 0,
                    crate::cards::StaticAbilityFragment::SourceMaxSpeedActivation(slot) => {
                        slot == index && self.game().state.players[controller.index()].speed >= 4
                    }
                    crate::cards::StaticAbilityFragment::SourceEntryModeActivation {
                        mode,
                        ability,
                    } => {
                        ability == index
                            && entry_modes::active_mode(self, self.reference(id)) == Some(mode)
                    }
                    _ => false,
                })
        });
        if !eligible {
            return false;
        }
        match object.zone {
            Zone::Battlefield => {
                // The evaluator itself uses only the immutable template and
                // earlier-layer predicates, never this query, so it is acyclic.
                ability_evaluation::evaluate_abilities(self).result.objects[id as usize]
                    .grants
                    .iter()
                    .any(|grant| {
                        grant.source == self.reference(id)
                            && grant.granting_card == object.card
                            && grant.kind == ability_order::GrantedAbilityKind::ActivatedTemplate(index)
                    })
            }
            Zone::Hand | Zone::Graveyard => {
                self.game().state.players[controller.index()].speed >= 4
                    && object.card.static_fragments().any(|fragment| matches!(fragment,
                            crate::cards::StaticAbilityFragment::SourceMaxSpeedActivation(slot) if *slot == index))
            }
            _ => false,
        }
    }
    fn granted_mana(&self, id: CardId) -> Vec<ability_order::GrantedManaAbility> {
        let layers = self
            .mana_needs_layers()
            .then(|| ability_evaluation::evaluate_abilities(self));
        self.granted_mana_with_layers(
            id,
            layers.as_deref(),
            self.contributor_providers().as_deref(),
            None,
        )
    }
    fn granted_mana_with_layers(
        &self,
        id: CardId,
        layers: Option<&ability_evaluation::AbilityEvaluation>,
        providers: Option<&characteristic_query::ContributorProviders>,
        census: Option<&[Option<GrantedSubtypes>]>,
    ) -> Vec<ability_order::GrantedManaAbility> {
        let mut grants = self.recipient_mana_grants_with_layers(id, layers, providers, census);
        // Two independent grants each count as the other's required ability,
        // even when neither can produce a color or be tapped right now.
        if grants.len() == 1
            && grants[0].production.base() == ManaProduction::SourceColorsWithOtherActivation
            && !self.has_other_activated_ability(id)
        {
            grants.clear();
        }
        grants
    }

    fn has_other_activated_ability(&self, id: CardId) -> bool {
        self.intrinsic_mana_color(id).is_some()
            || (self.printed_abilities_available(id)
                && self.definition(id).has_printed_activation(false))
            || inherited_activations::has_ability_other_than_flattened_mana(self, id)
    }

    fn mana_needs_layers(&self) -> bool {
        self.has_ability_removal()
            || returned_auras::has_rows(self)
            || self.roles().is_some_and(|roles| {
                roles.source_linked_effects.iter().any(|row| {
                    (row.kind.land_tap_production().is_some()
                        || row.kind == SourceLinkedEffectKind::ReturnedTreasure)
                        && source_linked_effects::active(self, row)
                })
            })
    }

    /// Layer-six mana abilities prior to their individual activation restrictions.
    fn recipient_mana_grants_with_layers(
        &self,
        id: CardId,
        layers: Option<&ability_evaluation::AbilityEvaluation>,
        providers: Option<&characteristic_query::ContributorProviders>,
        census: Option<&[Option<GrantedSubtypes>]>,
    ) -> Vec<ability_order::GrantedManaAbility> {
        if let Some(evaluation) = layers {
            let mut result = evaluation.result.objects[id as usize].mana.to_vec();
            if evaluation.result.objects[id as usize].printed_mana
                && result.iter().any(|grant| grant.subtype_derived)
                && self.kinds(id) & 2 != 0
                && !(!self.definition(id).is_land()
                    && evaluation.result.objects[id as usize].printed_mana
                    && self.definition(id).mana_color().is_some())
                && let Some(first) = self.intrinsic_mana_color_with_layers(id, Some(evaluation))
            {
                let mut production = [0; 6];
                production[first] = 1;
                if let Some(index) = result.iter().position(|grant| {
                    grant.subtype_derived
                        && grant.source == self.reference(id)
                        && grant.production == ManaProduction::Fixed(production)
                }) {
                    result.remove(index);
                }
            }
            return result;
        }
        let mut result = Vec::new();
        self.append_additional_basic_subtype_mana(id, &mut result);
        if self.game().state.self_granted_abilities.is_some() {
            result.extend(
                ability_evaluation::activation_grants(self, None)
                    .filter_map(|row| row.tap_mana_grant(self, id)),
            );
        }
        // Preserve provider order, but only inspect attachments on this
        // incarnation. The same visit index serves all mana recipients.
        let target = self.reference(id);
        let attachments = providers.map_or_else(
            || self.attachment_sources(),
            |index| index.attachments_for(target),
        );
        #[cfg(feature = "test-support")]
        MANA_GRANT_PROVIDER_ROWS.set(
            MANA_GRANT_PROVIDER_ROWS
                .get()
                .saturating_add(attachments.len()),
        );
        for &source in attachments {
            let reference = self.reference(source);
            if self.kinds(source) & 1 != 0 || !self.attachment_link(reference, target) {
                continue;
            }
            for fragment in self.object(source).card.static_fragments() {
                if let crate::cards::StaticAbilityFragment::AttachmentMana {
                    kinds,
                    sacrifice,
                    production,
                } = *fragment
                    && (kinds == 0 || self.kinds(id) & kinds != 0)
                {
                    result.push(ability_order::GrantedManaAbility {
                        source: reference,
                        production,
                        subtype_derived: false,
                        origin: None,
                        sacrifice,
                    });
                }
            }
        }
        let creature_types = if let Some(census) = census {
            census[id as usize]
        } else {
            (providers.is_some_and(|index| index.activations.has_creature_taps())
                && self.object(id).zone == Zone::Battlefield
                && self.kinds(id) & crate::cards::CREATURE_KIND != 0)
                .then(|| self.subtypes(id))
        };
        let mut inspect = |source| {
            #[cfg(feature = "test-support")]
            MANA_GRANT_PROVIDER_ROWS.set(MANA_GRANT_PROVIDER_ROWS.get().saturating_add(1));
            let reference = self.reference(source);
            for group in self.object(source).card.static_ability_groups() {
                if !entry_modes::group_enabled(self, reference, group) {
                    continue;
                }
                for fragment in group.fragments {
                    if let Some(production) =
                        self.static_tap_mana(reference, id, *fragment, creature_types)
                    {
                        result.push(ability_order::GrantedManaAbility {
                            source: reference,
                            production,
                            sacrifice: false,
                            subtype_derived: false,
                            origin: None,
                        });
                    }
                }
            }
        };
        if let Some(index) = providers {
            for &(_, source) in index.activations.taps_for(self, id, creature_types).iter() {
                inspect(source);
            }
        } else {
            for &source in self.static_sources() {
                inspect(source);
            }
        }
        result
    }
    fn append_additional_basic_subtype_mana(
        &self,
        id: CardId,
        result: &mut Vec<ability_order::GrantedManaAbility>,
    ) {
        let card = self.definition(id);
        if self.object(id).zone != Zone::Battlefield || self.kinds(id) & 2 == 0 {
            return;
        }
        // The caller handles ability removal through layer six. Here the first
        // basic type occupies TapMana, unless a nonland's printed ability already
        // occupies it. In that case every basic type is an additional grant.
        let printed = !card.is_land() && card.mana_color().is_some();
        let subtypes = self.subtypes(id);
        for color in subtypes.basic_land_colors(card).skip(usize::from(!printed)) {
            let mut production = [0; 6];
            production[color] = 1;
            result.push(ability_order::GrantedManaAbility {
                source: self.reference(id),
                production: ManaProduction::Fixed(production),
                sacrifice: false,
                subtype_derived: true,
                origin: None,
            });
        }
    }
    fn attachment_link(&self, source: ObjectRef, recipient: ObjectRef) -> bool {
        let object = self.object(source.card);
        object.zone == Zone::Battlefield
            && self.reference(source.card) == source
            && self.object(recipient.card).zone == Zone::Battlefield
            && self.reference(recipient.card) == recipient
            && object.attached_to == Some(recipient)
    }
    fn equipment_attached_to(&self, source: CardId, recipient: ObjectRef) -> bool {
        self.attachment_link(self.reference(source), recipient) && self.is_equipment(source)
    }
    /// CR 303.4b counts an Aura of either controller, even before attachment SBAs.
    fn enchanted(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && self.attachment_sources().iter().any(|&aura| {
                let source = self.object(aura);
                source.zone == Zone::Battlefield
                    && source.attached_to == Some(self.reference(id))
                    && self.is_aura(aura)
            })
    }
    fn enchanted_or_enchantment(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && (self.kinds(id) & 32 != 0 || self.enchanted(id))
    }
    fn equipped(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && ability_evaluation::equipped(self, self.reference(id))
    }
    /// Whether an Aura or Equipment is attached, and whether one qualifies as a modification.
    fn attachment_status(&self, target: ObjectRef) -> (bool, bool) {
        let object = self.object(target.card);
        if object.zone != Zone::Battlefield || self.reference(target.card) != target {
            return (false, false);
        }
        self.attachment_status_from(target, self.attachment_sources())
    }
    fn attachment_status_from(&self, target: ObjectRef, sources: &[CardId]) -> (bool, bool) {
        let object = self.object(target.card);
        let mut enchanted = false;
        for &id in sources {
            let attachment = self.object(id);
            if attachment.zone != Zone::Battlefield || attachment.attached_to != Some(target) {
                continue;
            }
            if self.is_equipment(id) {
                return (true, true);
            }
            if self.is_aura(id) {
                if attachment.controller == object.controller {
                    return (true, true);
                }
                enchanted = true;
            }
        }
        (enchanted, false)
    }
    fn has_modification(&self, id: CardId) -> bool {
        self.object(id).zone == Zone::Battlefield
            && (self.counter_amounts(id).has_any() || self.attachment_status(self.reference(id)).1)
    }
    fn attached(&self, source: ObjectRef, recipient: CardId) -> bool {
        self.attachment_link(source, self.reference(recipient))
            && self.kinds(source.card) & 1 == 0
            && ((self.is_aura(source.card)
                && if let Some(row) = returned_auras::row(self, source.card) {
                    returned_auras::matches_recipient(
                        self,
                        row.spec,
                        self.object(source.card).controller,
                        recipient,
                    )
                } else {
                    aura_kind_matches(
                        self,
                        self.definition(source.card),
                        self.object(source.card).text_changes,
                        recipient,
                    )
                })
                || (self.is_equipment(source.card) && self.kinds(recipient) & 1 != 0))
    }
    /// A static Aura trigger grant follows the actual attachment. An illegal
    /// recipient remains enchanted until the state-based action moves the Aura.
    fn attached_trigger_recipient(&self, source: ObjectRef, recipient: ObjectRef) -> bool {
        if self.is_aura(source.card) {
            self.kinds(source.card) & 1 == 0 && self.attachment_link(source, recipient)
        } else {
            self.reference(recipient.card) == recipient && self.attached(source, recipient.card)
        }
    }
    fn live_applies(&self, source: ObjectRef, effect: &LiveStaticEffect, id: CardId) -> bool {
        let target = self.object(id);
        let provider = self.object(source.card);
        if target.zone != Zone::Battlefield
            || self.kinds(id) & 1 == 0
            || provider.zone != Zone::Battlefield
            || self.reference(source.card) != source
        {
            return false;
        }
        let member = match effect.recipients {
            LiveStatRecipients::ControlledCreatureTokens => {
                target.controller == provider.controller && target.is_token()
            }
            LiveStatRecipients::CreatureTokens => target.is_token(),
            LiveStatRecipients::CreaturesWithoutSubtype(subtype) => {
                !self.subtypes(id).has(self.definition(id), subtype)
            }
            LiveStatRecipients::CreaturesWithoutSubtypeWithCounter { subtype, counter } => {
                self.counter_count(id, counter) > 0
                    && !self.subtypes(id).has(self.definition(id), subtype)
            }
            LiveStatRecipients::AttachedOfColor(color) => {
                self.attachment_link(source, self.reference(id))
                    && self.colors(id) & (1 << provider.text_changes.color(color).index()) != 0
            }
            LiveStatRecipients::Attached => provider.attached_to == Some(self.reference(id)),
            LiveStatRecipients::CreaturesAttackingYou => {
                self.attacking_defender(id) == Some(CombatDefender::Player(provider.controller))
            }
            LiveStatRecipients::EnchantedPlayerCreatures => {
                provider.attached_to_player == Some(target.controller)
            }
            LiveStatRecipients::ColoredCreatures(color) => {
                self.colors(id) & (1 << provider.text_changes.color(color).index()) != 0
            }
            LiveStatRecipients::EnchantedCreaturesYouControl => {
                target.controller == provider.controller && self.enchanted(id)
            }
            LiveStatRecipients::CreaturesOfSubtypeWhileAttachedToBasic { subtype, land_type } => {
                let land_type = provider.text_changes.subtype(land_type);
                self.subtypes(id).has(self.definition(id), subtype)
                    && provider.attached_to.is_some_and(|land| {
                        self.attachment_link(source, land)
                            && self.kinds(land.card) & 2 != 0
                            && self.definition(land.card).is_basic_land()
                            && self
                                .subtypes(land.card)
                                .has(self.definition(land.card), land_type)
                    })
            }
            LiveStatRecipients::EquippedCreaturesYouControl => {
                target.controller == provider.controller && self.equipped(id)
            }
            LiveStatRecipients::EnchantedOrEquippedCreaturesYouControl { tokens } => {
                target.controller == provider.controller
                    && tokens.is_none_or(|want| want == target.is_token())
                    && self.attachment_status(self.reference(id)).0
            }
            LiveStatRecipients::ControlledCreaturesWithCounter(kind) => {
                target.controller == provider.controller && self.counter_count(id, kind) != 0
            }
            LiveStatRecipients::ModifiedCreaturesYouControl => {
                target.controller == provider.controller && self.has_modification(id)
            }
            LiveStatRecipients::ColoredCreaturesYouControl(color) => {
                target.controller == provider.controller
                    && self.colors(id) & (1 << provider.text_changes.color(color).index()) != 0
            }
            LiveStatRecipients::OtherColoredCreaturesYouControl(color) => {
                target.controller == provider.controller
                    && self.reference(id) != source
                    && self.colors(id) & (1 << provider.text_changes.color(color).index()) != 0
            }
            LiveStatRecipients::ChosenColorCreaturesYouControl => {
                target.controller == provider.controller
                    && matches!(self.entry_value(source), Some(EntryChoiceValue::Color(color))
                        if self.colors(id) & (1 << color.index()) != 0)
            }
            LiveStatRecipients::OtherSnowOrSubtypeCreaturesYouControl(subtype) => {
                target.controller == provider.controller
                    && self.reference(id) != source
                    && (self.snow(id) || self.subtypes(id).has(self.definition(id), subtype))
            }
            LiveStatRecipients::Creatures {
                relation,
                other,
                enchanted_by_controller,
            } => {
                relation.matches(provider.controller, target.controller)
                    && (!other || self.reference(id) != source)
                    && (!enchanted_by_controller
                        || self.attachment_sources().iter().any(|&a| {
                            let aura = self.object(a);
                            aura.zone == Zone::Battlefield
                                && self.is_aura(a)
                                && aura.controller == provider.controller
                                && aura.attached_to == Some(self.reference(id))
                        }))
            }
        };
        member
            && effect.condition.is_none_or(|condition| {
                let matching = target.controller == provider.controller
                    && (self.subtypes(id).has(target.card, condition.subtype));
                matching != condition.negated
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CharacteristicWorld for Game {
    fn layer_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        Some(ability_evaluation::LayerOwner::Board(self))
    }
    fn game(&self) -> &Game {
        self
    }
    fn object(&self, id: CardId) -> &Object {
        &self.state.objects[id as usize]
    }
    fn life(&self, player: Player) -> i128 {
        self.state.players[player.index()].life
    }
    fn attacking(&self, id: CardId) -> bool {
        ability_evaluation::attacker(self, id).is_some()
    }
    fn controlled_creature_power_at_least(
        &self,
        player: Player,
        exclude: Option<ObjectRef>,
        minimum: i32,
    ) -> usize {
        ability_evaluation::controlled_creature_power_at_least(self, player, exclude, minimum)
    }
}

/// A cast proposal moves one exact object before sampling targets or costs.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct CastDepartureWorld<'a> {
    game: &'a Game,
    id: CardId,
    spell: Object,
    graveyard_owner: Option<Player>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn cast_departure(
        &self,
        source: ObjectRef,
        controller: Player,
    ) -> Option<CastDepartureWorld<'_>> {
        let original = self.state.objects.get(source.card as usize)?;
        if original.generation != source.generation
            || !matches!(
                original.zone,
                Zone::Hand | Zone::Graveyard | Zone::Exile | Zone::Library
            )
        {
            return None;
        }
        let mut spell = *original;
        spell.zone = Zone::Stack;
        spell.controller = controller;
        Some(CastDepartureWorld {
            game: self,
            id: source.card,
            spell,
            graveyard_owner: (original.zone == Zone::Graveyard && original.is_card())
                .then_some(original.owner),
        })
    }
}

impl CastDepartureWorld<'_> {
    // All candidates see the same departure. A nested cast may move a different
    // card, so its layers must be discarded before the outer scan resumes.
    pub(super) fn with_layers<T>(&self, visit: impl FnOnce(&Self) -> T) -> T {
        ability_evaluation::during_visit(self, || visit(self))
    }

    pub(super) fn with_definition(mut self, definition: Card) -> Self {
        self.spell.card = definition;
        self
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CharacteristicWorld for CastDepartureWorld<'_> {
    fn layer_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        // Target-dependent prices can reconstruct this same departure inside
        // the target visitor. The borrowed game fixes the original object and
        // graveyard history. Only controller and spell face can be overridden.
        Some(ability_evaluation::LayerOwner::Cast {
            game: self.game,
            source: self.reference(self.id),
            controller: self.spell.controller,
            definition: self.spell.card,
        })
    }
    fn game(&self) -> &Game {
        self.game
    }
    fn object(&self, id: CardId) -> &Object {
        if id == self.id {
            &self.spell
        } else {
            self.game.object(id)
        }
    }
    fn graveyard_card_type_masks(&self) -> [u16; 2] {
        // The departure only changes one off-battlefield object's location.
        // Existing graveyard definitions and battlefield type providers are intact.
        ability_evaluation::during_visit(self.game, || {
            let mut types = stat_values::graveyard_card_types_in_world(self.game);
            if let Some(owner) = self.graveyard_owner {
                types.remove_one(owner, self.game.kinds(self.id));
            }
            types.present
        })
    }
    fn graveyard_departure_count(&self, player: Player) -> u64 {
        self.game
            .graveyard_departure_count(player)
            .checked_add(u64::from(self.graveyard_owner == Some(player)))
            .capacity("projected graveyard departure history exhausted")
    }
    fn life(&self, player: Player) -> i128 {
        self.game.life(player)
    }
    fn attacking(&self, id: CardId) -> bool {
        self.game.attacking(id)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PlayerProtection {
    Opponents,
    CardName(crate::CardName),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlayerProtection {
    pub(super) fn matches<'a>(
        self,
        source_is_opposing: bool,
        source_name: impl FnOnce() -> &'a str,
    ) -> bool {
        match self {
            Self::Opponents => source_is_opposing,
            Self::CardName(name) => name.matches(source_name()),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn player_protections<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> impl Iterator<Item = (CardId, PlayerProtection)> + '_ {
    world
        .contributor_sources(|index| &index.protections)
        .filter(move |&id| {
            let object = world.object(id);
            object.zone == Zone::Battlefield && object.controller == player
        })
        .flat_map(move |id| {
            let source = world.reference(id);
            world
                .definition(id)
                .static_ability_groups()
                .iter()
                .enumerate()
                .flat_map(move |(index, group)| {
                    group.fragments.iter().filter_map(move |fragment| {
                        let protection = match fragment {
                            StaticAbilityFragment::PlayerProtectionFromOpponents => {
                                PlayerProtection::Opponents
                            }
                            StaticAbilityFragment::PlayerProtectionFromChosenName => {
                                let Some(EntryChoiceValue::CardName(name)) =
                                    world.entry_value(source)
                                else {
                                    return None;
                                };
                                PlayerProtection::CardName(name)
                            }
                            _ => return None,
                        };
                        characteristic_query::CharacteristicQuery::in_world(world)
                            .continuous_group_available(source, index, group)
                            .then_some((id, protection))
                    })
                })
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn player_protected_from_source<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    controller: Player,
    source_name: impl Fn() -> &'static str,
) -> bool {
    let name = std::cell::OnceCell::new();
    player_protections(world, player).any(|(_, protection)| {
        protection.matches(controller != player, || name.get_or_init(&source_name))
    })
}

/// Hexproof does not affect an Aura that enters attached without targeting.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn player_aura_can_enchant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    aura: Card,
    aura_name: &'static str,
    controller: Player,
    player: Player,
) -> bool {
    aura.enchants_player()
        && !world.game().player_protected_from_everything(player)
        && !player_protected_from_source(world, player, controller, || aura_name)
}

/// Check the prospective Aura and its exact prospective recipient in the same world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn aura_can_enchant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    aura: Card,
    controller: Player,
    colors: u8,
    subtypes: impl Fn() -> GrantedSubtypes,
    target: ObjectRef,
) -> bool {
    let kinds =
        characteristic_layers::add_nonland_permanent_artifact(world, controller, aura.kind_mask());
    aura_can_enchant_with_kinds(
        &characteristic_query::CharacteristicQuery::in_world(world),
        aura,
        TextChanges::default(),
        controller,
        colors,
        kinds,
        || aura.fixed_mana_value(),
        subtypes,
        target,
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(
    clippy::too_many_arguments,
    reason = "Live and prospective Auras can carry different source qualities"
)]
pub(super) fn aura_can_enchant_with_kinds<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    aura: Card,
    words: TextChanges,
    controller: Player,
    colors: u8,
    kinds: u16,
    source_value: impl Fn() -> u64,
    subtypes: impl Fn() -> GrantedSubtypes,
    target: ObjectRef,
) -> bool {
    let Some(spec) = aura.aura() else {
        return false;
    };
    let world = query.world();
    let object = world.object(target.card);
    let recipient = target.card;
    let same_controller = object.controller == controller;
    if object.zone != Zone::Battlefield || world.reference(recipient) != target {
        return false;
    }
    let source_subtypes = std::cell::OnceCell::new();
    // Check layer-six restrictions alongside protection at attachment and
    // state-based action time. The earlier type layer cannot query keywords.
    use crate::cards::EnchantRestriction;
    let allowed = match aura.enchant_restriction() {
        None => true,
        Some(EnchantRestriction::Nonbasic) => !world.definition(recipient).is_basic_land(),
        Some(EnchantRestriction::Tapped) => object.tapped,
        Some(EnchantRestriction::Colors(mask)) => world.colors(recipient) & words.colors(mask) != 0,
        Some(EnchantRestriction::WithoutColors(mask)) => {
            world.colors(recipient) & words.colors(mask) == 0
        }
        Some(EnchantRestriction::PowerAtMost(maximum)) => {
            query.stats(recipient).power <= i128::from(maximum)
        }
    };
    if !allowed {
        return false;
    }
    let keywords = query.keywords(recipient);
    aura.enchant_without_keyword()
        .is_none_or(|excluded| !keywords.contains(words.keywords(excluded)))
        && !keywords
            .protects_from_controller(colors, kinds, !same_controller, || source_value() % 2 == 1)
        && world
            .protection_exception(recipient)
            .is_none_or(|allowed| allowed == source_value())
        && !world
            .protections_from_source(
                recipient,
                || Some((colors, kinds, controller)),
                |subtype| source_subtypes.get_or_init(&subtypes).has(aura, subtype),
            )
            .prevents_enchanting()
        && aura_kind_matches(world, aura, words, recipient)
        && spec.relation.matches_controller(same_controller)
}

/// Evaluate the printed Aura restriction in either live or projected worlds.
/// Shared live enchant restriction for actual attachment/SBA and speculative entry.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn aura_kind_matches<W: CharacteristicWorld + ?Sized>(
    world: &W,
    aura: Card,
    words: TextChanges,
    id: CardId,
) -> bool {
    let Some(spec) = aura.aura() else {
        return false;
    };
    let kinds = world.kinds(id);
    let kind_match = match (spec.kinds, aura.aura_kind_or_subtype()) {
        (0, None) => kinds & (1 | 2 | 16 | 32 | 64 | 256) != 0,
        (mask, subtype) => {
            kinds & mask != 0
                || subtype.is_some_and(|name| {
                    world
                        .subtypes(id)
                        .has(world.definition(id), words.subtype(name))
                })
        }
    };
    kind_match
        && (kinds & 2 == 0 || !aura.enchant_nonland())
        && (!aura.enchant_basic() || world.definition(id).is_basic_land())
        && (!aura.enchant_legendary() || world.legendary(id))
        && aura_artifact_or_non_aura_enchantment(world, aura, id)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn aura_artifact_or_non_aura_enchantment<W: CharacteristicWorld + ?Sized>(
    world: &W,
    aura: Card,
    id: CardId,
) -> bool {
    if !aura.aura_artifact_or_non_aura_enchantment() {
        return true;
    }
    let kinds = world.kinds(id);
    kinds & 16 != 0 || (kinds & 32 != 0 && !world.subtypes(id).has(world.object(id).card, "Aura"))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait ManaInWorld {
    fn linked_exile_card_color<W: CharacteristicWorld + ?Sized>(
        world: &W,
        source: ObjectRef,
        origin: Option<u64>,
    ) -> Self;
    fn in_world<W: CharacteristicWorld + ?Sized>(self, world: &W, source: CardId) -> Self;
    fn in_world_for_controller<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
    ) -> Self;
    fn in_world_with_words<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
        words: TextChanges,
    ) -> Self;
    fn nonreflecting_mana_in_world<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
        words: TextChanges,
    ) -> Self;
}

impl ManaInWorld for ManaProduction {
    fn linked_exile_card_color<W: CharacteristicWorld + ?Sized>(
        world: &W,
        source: ObjectRef,
        origin: Option<u64>,
    ) -> Self {
        let mask = world.game().linked_exile_colors(world, source, origin);
        if mask == 0 {
            Self::Fixed([0; 6])
        } else {
            Self::Choice { mask, amount: 1 }
        }
    }
    /// Evaluate against the actual game or a speculative funding overlay.
    fn in_world<W: CharacteristicWorld + ?Sized>(self, world: &W, source: CardId) -> Self {
        self.in_world_for_controller(world, source, world.object(source).controller)
    }
    fn in_world_for_controller<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
    ) -> Self {
        let words = match self.base() {
            Self::ChoiceStat { .. } | Self::CountSubtype { .. } => {
                world.object(source).text_changes
            }
            _ => TextChanges::default(),
        };
        self.in_world_with_words(world, source, controller, words)
    }
    fn in_world_with_words<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
        words: TextChanges,
    ) -> Self {
        if let Self::BasicLandManaColors = self.base() {
            return reflected_mana::land_color(world, controller, true);
        }
        if let Self::LandManaColors { opponent } = self.base() {
            let lands = if opponent {
                controller.other()
            } else {
                controller
            };
            return reflected_mana::land_color(world, lands, false);
        }
        if let Self::ControlledLandManaTypes {
            gates_only,
            with_plus_one,
        } = self.base()
        {
            return reflected_mana::production(
                world,
                controller,
                source,
                gates_only,
                with_plus_one,
            );
        }
        self.nonreflecting_mana_in_world(world, source, controller, words)
    }
    fn nonreflecting_mana_in_world<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        controller: Player,
        words: TextChanges,
    ) -> Self {
        match self.base() {
            Self::Tagged { .. } => unreachable!("mana tags were removed by base"),
            Self::TapSourcePowerChoice { mask } => {
                let amount = u32::try_from(power_after_source_tap(world, source).max(0))
                    .capacity("mana representation exhausted");
                if amount == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice { mask, amount }
                }
            }
            Self::TapGreatestControlledCreaturePower { colors } => {
                let amount = greatest_creature_power_after_tap(world, source, controller)
                    .unwrap_or(0)
                    .max(0);
                let amount = u32::try_from(amount).capacity("mana representation exhausted");
                if amount == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice {
                        mask: colors,
                        amount,
                    }
                }
            }
            Self::Devotion => Self::ColorAmounts(std::array::from_fn(|color| {
                u32::try_from(stat_values::devotion_in_world(
                    world,
                    controller,
                    1 << color,
                ))
                .capacity("mana representation exhausted")
            })),
            Self::TapChoiceAtCreaturePowerThreshold {
                colors,
                power,
                below,
                at_least,
            } => {
                let meets_threshold = greatest_creature_power_after_tap(world, source, controller)
                    .is_some_and(|greatest| greatest >= i128::from(power));
                let amount = u32::from(if meets_threshold { at_least } else { below });
                if amount == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice {
                        mask: colors,
                        amount,
                    }
                }
            }
            Self::TapManaAtCreaturePowerThreshold {
                color,
                power,
                below,
                at_least,
            } => {
                let meets_threshold = greatest_creature_power_after_tap(world, source, controller)
                    .is_some_and(|greatest| greatest >= i128::from(power));
                let mut mana = [0; 6];
                mana[usize::from(color)] =
                    u32::from(if meets_threshold { at_least } else { below });
                Self::Fixed(mana)
            }
            // Announcements offer the colorless selection marker; the paid
            // sacrifice binds the actual output before mana is produced.
            Self::SacrificeManaValue(_) => Self::Fixed([0; 6]),
            Self::SourcePower { color } => {
                let mut mana = [0; 6];
                mana[usize::from(color)] = u32::try_from(world.power(source).max(0))
                    .capacity("mana representation exhausted");
                Self::Fixed(mana)
            }
            Self::SourcePowerSplit { first, second } => {
                let power = if world.kinds(source) & 1 == 0 {
                    0
                } else {
                    world.power(source)
                };
                Self::split_for_power(first, second, power)
            }
            Self::AnyColorChangingSource(amount) => Self::any_color(amount),
            Self::GraveyardCardColors => {
                let mask = ability_evaluation::graveyard_card_colors(world)[controller.index()];
                if mask == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice { mask, amount: 1 }
                }
            }
            Self::SourceColorsWithOtherActivation | Self::SourceColors => {
                let mask = world.colors(source);
                if mask == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice { mask, amount: 1 }
                }
            }
            Self::CommanderIdentity => {
                let mask = world
                    .game()
                    .commander(controller)
                    .map_or(0, Card::color_identity);
                if mask == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice { mask, amount: 1 }
                }
            }
            Self::ControlledLandManaTypes { .. }
            | Self::LandManaColors { .. }
            | Self::BasicLandManaColors => {
                unreachable!("reflected mana uses the land type inventory")
            }
            Self::ColorsAmongControlledPermanents => {
                let mask = self::controlled_colors(world, controller);
                Self::Fixed(std::array::from_fn(|i| {
                    u32::from(i < 5 && mask & (1 << i) != 0)
                }))
            }
            Self::TapLegendaryPermanentColor | Self::TapLegendaryCreatureOrPlaneswalkerColor => {
                let limits_kinds = matches!(self, Self::TapLegendaryCreatureOrPlaneswalkerColor);
                let cached = limits_kinds
                    .then(|| {
                        ability_evaluation::stable_mox_amber_colors(
                            world,
                            world.reference(source),
                            controller,
                            || {
                                legendary_mana_colors(world, controller, true, |id| {
                                    world.legendary(id)
                                })
                            },
                        )
                    })
                    .flatten();
                let mask = cached.unwrap_or_else(|| {
                    let mut object = *world.object(source);
                    object.tapped = true;
                    let tapped = SourceTappedWorld {
                        parent: world,
                        source,
                        object,
                    };
                    let grants = std::cell::LazyCell::new(|| {
                        characteristic_layers::legendary_grant_recipients(&tapped)
                    });
                    legendary_mana_colors(&tapped, controller, limits_kinds, |id| {
                        tapped.copiable_legendary(id)
                            || grants.contains(linear::identity(Some(tapped.reference(id))))
                    })
                });
                if mask == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice { mask, amount: 1 }
                }
            }
            Self::ChoiceStat { colors, amount } => {
                let amount = world.game().stat_with_words(
                    world,
                    *amount,
                    world.reference(source),
                    controller,
                    &|| {
                        world
                            .game()
                            .craft_material_power(world, world.reference(source))
                    },
                    words,
                );
                let amount = u32::try_from(amount.max(0)).capacity("mana representation exhausted");
                if amount == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::Choice {
                        mask: colors,
                        amount,
                    }
                }
            }
            Self::ChosenColor(amount) => {
                let mut mana = [0; 6];
                if let Some(EntryChoiceValue::Color(color)) =
                    world.entry_value(world.reference(source))
                {
                    mana[color.index()] = amount;
                }
                Self::Fixed(mana)
            }
            Self::DistinctCreaturePowers => {
                // Mana resolves after the source is tapped; power and even creature
                // status can depend on that tap in either the live or projected world.
                let mut object = *world.object(source);
                object.tapped = true;
                let tapped = SourceTappedWorld {
                    parent: world,
                    source,
                    object,
                };
                let amount = u32::try_from(tapped.distinct_controlled_creature_powers(controller))
                    .capacity("mana representation exhausted");
                if amount == 0 {
                    Self::Fixed([0; 6])
                } else {
                    Self::any_color(amount)
                }
            }
            Self::LinkedExileCardColor => Self::linked_exile_card_color(
                world,
                world.reference(source),
                world.ability_origin(source),
            ),
            Self::CraftMaterialColors => {
                let mask = world.game().craft_colors(world, world.reference(source));
                Self::Fixed(std::array::from_fn(|index| {
                    u32::from(index < 5 && mask & (1 << index) != 0)
                }))
            }
            Self::MonocoloredPermanentColors => {
                let mut mask = 0u8;
                for id in 0..world.game().state.objects.len() {
                    let id = id as CardId;
                    let object = world.object(id);
                    if object.zone == Zone::Battlefield && object.controller == controller {
                        let colors = world.colors(id);
                        if colors.count_ones() == 1 {
                            mask |= colors;
                        }
                    }
                }
                let mut mana = [0; 6];
                for (index, amount) in mana.iter_mut().enumerate().take(5) {
                    *amount = u32::from(mask & (1 << index) != 0);
                }
                Self::Fixed(mana)
            }
            Self::CountSubtype { color, subtype } => {
                let subtype = words.subtype(subtype);
                let count = world
                    .game()
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| {
                        let object = world.object(*id as CardId);
                        object.zone == Zone::Battlefield
                            && object.controller == controller
                            && (world.subtypes(*id as CardId).has(object.card, subtype))
                    })
                    .count();
                let mut mana = [0; 6];
                mana[usize::from(color)] =
                    u32::try_from(count).capacity("mana representation exhausted");
                Self::Fixed(mana)
            }
            value => value,
        }
    }
}

fn legendary_mana_colors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    limits_kinds: bool,
    legendary: impl Fn(CardId) -> bool,
) -> u8 {
    let mut mask = 0;
    for id in 0..world.game().state.objects.len() {
        if limits_kinds {
            legality_work::charge(1);
            #[cfg(feature = "test-support")]
            MOX_AMBER_COLOR_ROWS.set(MOX_AMBER_COLOR_ROWS.get().saturating_add(1));
        }
        let id = id as CardId;
        let permanent = world.object(id);
        if permanent.zone == Zone::Battlefield
            && permanent.controller == controller
            && legendary(id)
            && (!limits_kinds || world.kinds(id) & (1 | crate::cards::PLANESWALKER_KIND) != 0)
        {
            mask |= world.colors(id) & 31;
            if mask == 31 {
                break;
            }
        }
    }
    mask
}

/// Only the source tap changes in this borrowed production world. Every other
/// fact, including virtual departures, copies, counters and entry projections,
/// is read from the parent world. No events are emitted by a feasibility query.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct SourceTappedWorld<'a, W: CharacteristicWorld + ?Sized> {
    parent: &'a W,
    source: CardId,
    object: Object,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<W: CharacteristicWorld + ?Sized> CharacteristicWorld for SourceTappedWorld<'_, W> {
    fn characteristic_row_owner(&self) -> Option<ability_evaluation::LayerOwner> {
        self.parent.characteristic_row_owner()
    }
    fn library_top_hidden_by_payment(&self, owner: Player) -> bool {
        self.parent.library_top_hidden_by_payment(owner)
    }

    fn departed_source_power(&self, source: ObjectRef) -> Option<i128> {
        self.parent.departed_source_power(source)
    }
    fn departed_source_counter_count(&self, source: ObjectRef, kind: CounterKind) -> Option<u64> {
        self.parent.departed_source_counter_count(source, kind)
    }
    fn departed_source_subtypes(&self, source: ObjectRef) -> Option<(Card, GrantedSubtypes)> {
        self.parent.departed_source_subtypes(source)
    }
    fn game(&self) -> &Game {
        self.parent.game()
    }
    fn prospective_entrant(&self) -> Option<CardId> {
        self.parent.prospective_entrant()
    }
    fn day_night(&self) -> Option<crate::cards::DayNight> {
        self.parent.day_night()
    }
    fn projected_craft_materials(&self, source: ObjectRef) -> &[ObjectRef] {
        self.parent.projected_craft_materials(source)
    }
    fn battle_protector(&self, object: ObjectRef) -> Option<Player> {
        self.parent.battle_protector(object)
    }
    fn object(&self, id: CardId) -> &Object {
        if id == self.source {
            &self.object
        } else {
            self.parent.object(id)
        }
    }
    fn temporary_copy_view(&self, object: ObjectRef) -> Option<TemporaryCopyView> {
        self.parent.temporary_copy_view(object)
    }
    fn life(&self, p: Player) -> i128 {
        self.parent.life(p)
    }
    fn unspent_mana(&self, player: Player) -> u128 {
        self.parent.unspent_mana(player)
    }
    fn artifact_activated_this_turn(&self, player: Player) -> bool {
        self.parent.artifact_activated_this_turn(player)
    }
    fn exhaust_activated_this_turn(&self, player: Player) -> bool {
        self.parent.exhaust_activated_this_turn(player)
    }
    fn has_enduring_story(&self, player: Player) -> bool {
        self.parent.has_enduring_story(player)
    }
    fn has_citys_blessing(&self, player: Player) -> bool {
        self.parent.has_citys_blessing(player)
    }
    fn life_gained_amount(&self, p: Player) -> u128 {
        self.parent.life_gained_amount(p)
    }
    fn damage_turn(&self, player: Player) -> turn_facts::PlayerDamageTurn<'_> {
        self.parent.damage_turn(player)
    }
    fn player_damage_history(&self) -> &[PlayerDamageHistoryView] {
        self.parent.player_damage_history()
    }
    fn life_lost_amount(&self, p: Player) -> u128 {
        self.parent.life_lost_amount(p)
    }
    fn attacking(&self, id: CardId) -> bool {
        self.parent.attacking(id)
    }
    fn static_sources(&self) -> &[CardId] {
        self.parent.static_sources()
    }
    fn trigger_multiplier_sources(&self) -> &[CardId] {
        self.parent.trigger_multiplier_sources()
    }
    fn attachment_sources(&self) -> &[CardId] {
        self.parent.attachment_sources()
    }
    fn has_attachment_sources(&self) -> bool {
        self.parent.has_attachment_sources()
    }
    fn controls(&self) -> Option<&continuous_control::ControlState> {
        self.parent.controls()
    }
    fn roles(&self) -> Option<&roles::RoleState> {
        self.parent.roles()
    }
    fn entry_rows(&self) -> &entry_choices::Rows {
        self.parent.entry_rows()
    }
    fn stored_recipe(&self, id: CardId) -> Option<CopyRecipe> {
        self.parent.stored_recipe(id)
    }
    fn copy_rows_state(&self) -> &copies::Rows {
        self.parent.copy_rows_state()
    }
    fn ability_origin(&self, id: CardId) -> Option<u64> {
        self.parent.ability_origin(id)
    }
    fn named_counter_rows(&self) -> &[live_counters::NamedCounterRow] {
        self.parent.named_counter_rows()
    }
    fn counter_amounts(&self, id: CardId) -> CounterAmounts<'_> {
        self.parent.counter_amounts(id)
    }
    fn creatures_died(&self) -> u64 {
        self.parent.creatures_died()
    }
    fn nontoken_creatures_died(&self) -> u64 {
        self.parent.nontoken_creatures_died()
    }
    fn non_zombie_creature_died(&self) -> bool {
        self.parent.non_zombie_creature_died()
    }
    fn controlled_creatures_died(&self, player: Player) -> u64 {
        self.parent.controlled_creatures_died(player)
    }
    fn graveyard_departure_count(&self, player: Player) -> u64 {
        self.parent.graveyard_departure_count(player)
    }
    fn food_sacrificed(&self, player: Player) -> bool {
        self.parent.food_sacrificed(player)
    }
    fn permanents_sacrificed(&self, player: Player) -> u64 {
        self.parent.permanents_sacrificed(player)
    }
    fn zone_change_turn_history(&self) -> turn_facts::ZoneChangeTurnHistory {
        self.parent.zone_change_turn_history()
    }
    fn counter_placements_this_turn(&self) -> &counter_placement_history::Rows {
        self.parent.counter_placements_this_turn()
    }
    fn graveyard_borrowing_state(&self) -> &graveyard_borrowing::Rows {
        self.parent.graveyard_borrowing_state()
    }
    fn borrowed_slots_state(&self) -> &borrowed_activations::SlotRows {
        self.parent.borrowed_slots_state()
    }
    fn borrowed_slots(&self) -> &[borrowed_activations::SlotRow] {
        self.parent.borrowed_slots()
    }
    fn visit_active_borrowed_uses(&self, record: &mut dyn FnMut(ObjectRef, u64)) {
        self.parent.visit_active_borrowed_uses(record)
    }
    fn entry_controller_this_turn(&self, source: ObjectRef) -> Option<Player> {
        self.parent.entry_controller_this_turn(source)
    }
    fn lands_entered_this_turn(&self, player: Player) -> u64 {
        self.parent.lands_entered_this_turn(player)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn greatest_creature_power_after_tap<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: CardId,
    controller: Player,
) -> Option<i128> {
    fn greatest<W: CharacteristicWorld + ?Sized>(world: &W, controller: Player) -> Option<i128> {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        (0..world.game().state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                let object = world.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == controller
                    && world.kinds(id) & 1 != 0
            })
            .map(|id| query.stats(id).power)
            .max()
    }
    let object = world.object(source);
    if object.tapped || object.zone != Zone::Battlefield {
        greatest(world, controller)
    } else {
        let mut object = *object;
        object.tapped = true;
        let tapped = SourceTappedWorld {
            parent: world,
            source,
            object,
        };
        greatest(&tapped, controller)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn power_after_source_tap<W: CharacteristicWorld + ?Sized>(world: &W, source: CardId) -> i128 {
    let mut object = *world.object(source);
    object.tapped = true;
    SourceTappedWorld {
        parent: world,
        source,
        object,
    }
    .power(source)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn controlled_colors<W: CharacteristicWorld + ?Sized>(world: &W, actor: Player) -> u8 {
    (0..world.game().state.objects.len()).fold(0, |mask, id| {
        let id = id as CardId;
        let object = world.object(id);
        mask | if object.zone == Zone::Battlefield && object.controller == actor {
            world.colors(id) & 31
        } else {
            0
        }
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn graveyard_subtype<W: CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    subtype: &str,
) -> bool {
    (0..world.game().state.objects.len()).any(|id| {
        let id = id as CardId;
        let object = world.object(id);
        object.zone == Zone::Graveyard
            && object.owner == actor
            && object.is_card()
            && world.subtypes(id).has(object.card, subtype)
    })
}
