//! Cold owned facts for immediate entries inside a declared cost transaction.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct PaymentContinuation<'g> {
    head: &'g Announcement,
    pub(super) outer: &'g [mana_announcements::ManaAnnouncement],
    quality: Option<&'g mana_lots::Quality>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PaymentContinuation<'_> {
    pub(super) fn selects(&self, id: CardId) -> bool {
        self.head
            .additional
            .is_some_and(|selected| selected.card == id)
            || self
                .head
                .convoke
                .as_ref()
                .is_some_and(|frame| frame.delved.iter().any(|selected| selected.card == id))
            || self.outer.iter().any(|frame| {
                frame
                    .announcement
                    .additional
                    .is_some_and(|selected| selected.card == id)
                    || frame
                        .announcement
                        .convoke
                        .as_ref()
                        .is_some_and(|contributors| {
                            contributors
                                .delved
                                .iter()
                                .any(|selected| selected.card == id)
                        })
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    fn collect_funding_references(&self, exact: &mut HashSet<CardId>) {
        let mut add = |object: ObjectRef| {
            exact.insert(object.card);
        };
        if let Some(source) = self.item.source {
            add(source.object);
        }
        self.visit_declared_cost_objects(&mut add);
        if let Some(permission) = &self.limited_cast_permission {
            add(permission.source());
        }
        if let Some(grant) = &self.item.attachment_trigger {
            add(grant.grantor);
            add(grant.recipient);
        }
        if let Some(object) = self.item.attached_activation_tap_cost() {
            add(object);
        }
        if let Some(object) = self.item.source_attachment {
            add(object);
        }
        for target in &self.item.targets {
            if let Some(object) = target.object {
                add(object);
            }
        }
        if let Some(subject) = &self.item.reflexive_subject {
            add(subject.object);
            for &object in &subject.additional_objects {
                add(object);
            }
        }
    }

    /// Objects already selected to pay the enclosing spell or activation.
    pub(in crate::engine) fn visit_declared_cost_objects(&self, mut add: impl FnMut(ObjectRef)) {
        if let Some(object) = self.additional {
            add(object);
        }
        if let Some(objects) = &self.additional_group {
            for &object in objects.iter() {
                add(object);
            }
        }
        if let Some(objects) = &self.creature_counter_cost {
            for &(object, _) in objects.iter() {
                add(object);
            }
        }
        if let Some(forage) = &self.forage {
            for &object in &forage.selected {
                add(object);
            }
        }
        if let Some(evidence) = &self.evidence {
            for &object in &evidence.selected {
                add(object);
            }
        }
        if let Some(conspire) = &self.conspire {
            for row in conspire.iter() {
                add(row.grant.source);
                for object in row.objects.into_iter().flatten() {
                    add(object);
                }
            }
        }
        if let Some(casualty) = &self.casualty {
            for row in casualty.iter() {
                add(row.grant.source);
                if let Some(object) = row.sacrifice {
                    add(object);
                }
            }
        }
        if let Some(convoke) = &self.convoke {
            for row in &convoke.selected {
                add(row.object);
            }
            for &object in convoke.improvised.iter().chain(&convoke.substituted) {
                add(object);
            }
            for &object in &convoke.delved {
                add(object);
            }
        }
        if let Some(costs) = &self.cast_costs {
            for &object in &costs.teammates {
                add(object);
            }
            if let Some(selection) = &costs.origin_forage {
                for &object in &selection.selected {
                    add(object);
                }
            }
            for row in &costs.clauses {
                match row.clause {
                    CastCostClause::Blight {
                        selected: Some(object),
                        ..
                    }
                    | CastCostClause::Harmonize(object) => add(object),
                    CastCostClause::SneakReturn(Some(object))
                    | CastCostClause::WebSlingingReturn(Some(object)) => add(object),
                    CastCostClause::BeamMeUpReturn(Some(object), _) => add(object),
                    _ => (),
                }
            }
        }
        if let Some(object) = self.harmonizer.flatten() {
            add(object);
        }
        if let Some(objects) = &self.item.craft_materials {
            for &object in objects.iter() {
                add(object);
            }
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct EntryProjection {
    pub rng: Rng,
    /// Opt-in restoration origins; these are copy changes, never entry history.
    pub copy_origins: Vec<(ObjectRef, Option<u64>)>,
    pub provided_origins: Vec<(ObjectRef, Option<u64>)>,
    pub temporary_copies: temporary_copy::Rows,
    pub manifested: Vec<(ObjectRef, Card)>,
    pub static_sources: Vec<CardId>,
    pub attachment_sources: Vec<CardId>,
    pub roles: roles::RoleState,
    pub hand_size: hand_size::HandSizeState,
    pub controls: continuous_control::ControlState,
    pub entry_values: Vec<entry_choices::ChoiceRow>,
    pub order: Vec<ObjectRef>,
    /// Every committed entry, independent of whether it provides a timestamped
    /// continuous effect. Power-up and public entry facts use this exact history.
    pub entered: Vec<EntryTurnFact>,
    pub craft_materials: Vec<(ObjectRef, Vec<ObjectRef>)>,
    pub lands_entered: [u64; 2],
    pub battle_protectors: Vec<(ObjectRef, Player)>,
    pub consumed: Vec<ObjectRef>,
    pub counter: Option<replacements::CounterPreview>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryProjection {
    fn from_world(w: &FundingState<'_>) -> Self {
        let mut hand_size = w
            .game
            .state
            .hand_size
            .as_deref()
            .cloned()
            .unwrap_or_default();
        hand_size.sources.retain(|row| {
            w.reference(row.source.card) == row.source
                && w.object(row.source.card).zone == Zone::Battlefield
        });
        hand_size
            .linked
            .retain(|row| row.active(w.object(row.source.card)));
        Self {
            rng: w.game.state.rng,
            copy_origins: Vec::new(),
            provided_origins: Vec::new(),
            temporary_copies: w.temporary_copy_rows_state().clone(),
            manifested: w
                .game
                .state
                .manifest
                .as_ref()
                .map_or_else(Vec::new, |state| {
                    state
                        .permanents
                        .iter()
                        .filter(|row| {
                            w.reference(row.object.card) == row.object
                                && w.object(row.object.card).zone == Zone::Battlefield
                        })
                        .map(|row| (row.object, row.underlying))
                        .collect()
                }),
            static_sources: w.static_sources().to_vec(),
            attachment_sources: w.attachment_sources().to_vec(),
            roles: w.roles().cloned().unwrap_or_default(),
            hand_size,
            controls: w.controls().cloned().unwrap_or_default(),
            entry_values: w.entry_values().to_vec(),
            order: Vec::new(),
            entered: Vec::new(),
            craft_materials: Vec::new(),
            lands_entered: std::array::from_fn(|p| w.game.state.players[p].lands_entered_this_turn),
            battle_protectors: Vec::new(),
            consumed: Vec::new(),
            counter: None,
        }
    }
    fn register(&mut self, source: ObjectRef, card: Card) -> u64 {
        self.order.push(source);
        let timestamp = self.roles.next_timestamp();
        self.register_at(source, card, timestamp)
    }
    pub(super) fn register_at(&mut self, source: ObjectRef, card: Card, timestamp: u64) -> u64 {
        if !self.static_sources.contains(&source.card) {
            self.static_sources.push(source.card);
        }
        if card.is_attachment_source() && !self.attachment_sources.contains(&source.card) {
            self.attachment_sources.push(source.card);
        }
        if let Some(spec) = card.base_stat_setter() {
            self.roles.base_stats.push(BaseStatsEffectView {
                recipient: source,
                source,
                power: spec.power,
                toughness: spec.toughness,
                timestamp,
                static_source: true,
                permanent: false,
                expires_at_next_turn_of: None,
            });
        }
        if !card.live_static_effects().is_empty() {
            self.roles.live_static.push(LiveStaticSourceView {
                source,
                timestamp,
                effects: card.live_static_effects(),
            });
        }
        if card.has_layer6_provider() {
            use crate::cards::StaticAbilityFragment as F;
            self.roles
                .ability_timestamps
                .push(AbilitySourceTimestampView { source, timestamp });
            if card.static_ability_groups().iter().any(|g| {
                g.fragments.iter().any(|f| {
                    matches!(
                        f,
                        F::RemoveAttachedAbilities
                            | F::RemoveLiveAbilities(_)
                            | F::LoyaltyPlaneswalkerCreature
                    )
                })
            }) {
                self.roles.ability_removal_sources.push(source);
            }
            if card.static_ability_groups().iter().any(|g| {
                g.fragments.iter().any(|f| {
                    matches!(
                        f,
                        F::AttachedCharacteristics(_)
                            | F::AttachedCreatureBase(..)
                            | F::LoyaltyPlaneswalkerCreature
                            | F::AttachedChosenColor
                            | F::ControlledArtifactFood(_)
                            | F::OtherCreaturesFood(_)
                            | F::ControlledLandsAllBasicTypes
                            | F::ControlledNontokenArtifactsAreLands
                            | F::ControlledNontokenCreaturesGainLandType(_)
                            | F::ControlledNonlandPermanentsAreArtifacts
                            | F::NonbasicLandTypeWhileCounter { .. }
                            | F::ControlledNonlandAllColors
                    )
                })
            }) {
                self.roles.characteristic_sources.push(source);
            }
        }
        timestamp
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    pub(super) fn prepare_entry_projection(&mut self) {
        if self.entry_projection.is_none() {
            self.entry_projection = Some(Box::new(EntryProjection::from_world(self)));
            self.power_sensitive = true;
            for (id, object) in self.game.state.objects.iter().enumerate() {
                if !self.resources.iter().any(|r| r.id == id as CardId) {
                    self.resources.push(Resource {
                        id: id as CardId,
                        object: object.clone(),
                        attacking: self
                            .game
                            .state
                            .attackers
                            .iter()
                            .any(|r| r.card == id as CardId),
                    });
                }
            }
        }
    }
    /// Current links are immutable rules records. Exact virtual incarnations decide
    /// whether each immediate zone-change effect still has an object to return.
    pub(super) fn visit_linked_returns(&self, emit: &mut dyn FnMut(&Self) -> bool) -> bool {
        self.visit_synced_bound_faces(&mut |world| world.visit_linked_returns_after_sync(emit))
    }
    fn visit_linked_returns_after_sync(&self, emit: &mut dyn FnMut(&Self) -> bool) -> bool {
        if self.game.state.exile_links.is_empty() {
            return emit(self);
        }
        let links = self
            .game
            .state
            .exile_links
            .iter()
            .filter(|link| {
                let source = self.object(link.source.card);
                let exiled = self.object(link.exiled.card);
                (!matches!(source.zone, Zone::Battlefield | Zone::PhasedOut)
                    || self.reference(link.source.card) != link.source)
                    && exiled.zone == Zone::Exile
                    && self.reference(link.exiled.card) == link.exiled
                    && !exiled.is_token()
                    && self
                        .entry_projection
                        .as_ref()
                        .is_none_or(|p| !p.consumed.contains(&link.exiled))
            })
            .collect::<Vec<_>>();
        if links.is_empty() {
            return emit(self);
        }
        let query = characteristic_query::CharacteristicQuery::in_world(self);
        let moves = links
            .into_iter()
            .map(|link| {
                entries::EntryMove::from_view(
                    query.object_view(link.exiled.card),
                    link.return_zone,
                    false,
                )
            })
            .collect::<Vec<_>>();
        if moves.is_empty() {
            return emit(self);
        }
        let mut next = self.clone();
        next.prepare_entry_projection();
        next.entry_projection
            .as_mut()
            .unwrap()
            .consumed
            .extend(moves.iter().map(|m| m.before.reference));
        next.visit_entry_moves(moves, true, None, emit)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    /// Evaluate one hypothetical entrant with current continuous effects, its
    /// own static effects, and entry-characteristic effects. Other simultaneous
    /// entrants are deliberately absent for replacement-effect assessment.
    #[cfg(feature = "test-support")]
    pub(super) fn preview_entry_stats(&self, movement: &entries::EntryMove) -> Option<Stats> {
        self.preview_entry_view(movement).map(|view| Stats {
            power: view.power,
            toughness: view.toughness,
        })
    }
    pub(super) fn preview_entry_view(&self, movement: &entries::EntryMove) -> Option<ObjectView> {
        self.with_entry_preview(movement, |world| {
            characteristic_query::CharacteristicQuery::in_world(world)
                .object_view(movement.before.id)
        })
    }

    pub(super) fn projected_uncast_entry_is_creature(&self, movement: &entries::EntryMove) -> bool {
        let mut preview = movement.replacement_preview();
        preview.counters = self.entry_counters(&preview);
        entry_choices::reapply_early_value_counters(self, &mut preview);
        entry_tap::ObservableEntryEffect::apply_completed_reveal(&mut preview);
        self.preview_entry_view(&preview)
            .map_or_else(|| preview.entry_kinds() & 1 != 0, |view| view.is_creature())
    }

    pub(super) fn exile_projected_entry(&self, movement: &mut entries::EntryMove) {
        movement.entry_replacement_selected = false;
        if self.graveyard_exile_prohibited(movement.before.id) {
            movement.skipped = true;
        } else {
            movement.destination = Zone::Exile;
            movement.zone_plan = None;
        }
    }

    fn projected_entry_replacement_entrant_kind(
        &self,
        moves: &[entries::EntryMove],
        index: usize,
        movement: &entries::EntryMove,
    ) -> Option<entry_devour::EntryReplacementEffectKind> {
        use entry_devour::EntryReplacementEffectKind;
        if !movement.is_uncast_card_entry(self)
            || !self.projected_uncast_entry_is_creature(movement)
        {
            return None;
        }
        let abilities = || {
            self.preview_entry_view(&movement.replacement_preview())
                .is_some_and(|view| view.printed_abilities_available())
        };
        if entry_devour::needs_devour(movement)
            && movement.devour_preparation.is_none()
            && abilities()
            && self
                .resources
                .iter()
                .any(|r| entry_devour::is_candidate(self, moves, index, r.id))
        {
            return Some(EntryReplacementEffectKind::Devour);
        }
        if movement.early_entry_choice.is_none()
            && let Some(effect) = entry_tap::ObservableEntryEffect::for_move(movement)
            && effect.is_available(self, movement)
            && abilities()
        {
            return Some(effect.order_kind());
        }
        Some(EntryReplacementEffectKind::Exile)
    }

    /// Replacement selection uses existing effects and the entrant's own
    /// static abilities, but not an effect created simultaneously by its return.
    pub(super) fn entry_replacement_has_subtype(
        &self,
        movement: &entries::EntryMove,
        subtype: &str,
    ) -> bool {
        self.with_entry_preview(&movement.replacement_preview(), |world| {
            let id = movement.before.id;
            world.subtypes(id).has(world.object(id).card, subtype)
        })
        .unwrap_or(false)
    }

    /// CR614.12 eligibility is read from this entrant alone in its pre-entry world.
    pub(super) fn entry_counter_bonus_by_mana_value(
        &self,
        movement: &entries::EntryMove,
        filter: ReplacementFilter,
        maximum: u64,
        at_most: u16,
        above: u16,
    ) -> Option<u64> {
        self.with_entry_preview(&movement.replacement_preview(), |world| {
            let id = movement.before.id;
            replacements::entry_filter_matches(world, filter, id).then(|| {
                u64::from(if CharacteristicWorld::mana_value(world, id) <= maximum {
                    at_most
                } else {
                    above
                })
            })
        })
        .flatten()
    }
    pub(super) fn preview_entry_riot(
        &self,
        movement: &entries::EntryMove,
    ) -> Option<riot::Preparation> {
        self.with_entry_preview(&movement.replacement_preview(), |world| {
            let id = movement.before.id;
            let remaining =
                characteristic_query::CharacteristicQuery::in_world(world).riot_instances(id);
            riot::Preparation {
                remaining,
                // Like other entry counters, use the entrant's projected kinds
                // and the existing battlefield's global prohibitions.
                can_add_counter: remaining != 0
                    && !replacements::global_counters_prohibited(
                        self,
                        CharacteristicWorld::kinds(world, id),
                    ),
                haste: false,
            }
        })
        .filter(|offer| offer.remaining != 0)
    }

    fn with_entry_preview<T>(
        &self,
        movement: &entries::EntryMove,
        mut inspect: impl FnMut(&Self) -> T,
    ) -> Option<T> {
        if movement.skipped || movement.destination != Zone::Battlefield {
            return None;
        }
        let mut seed = self.clone();
        seed.prospective_entrant = Some(movement.before.id);
        if !seed.resources.iter().any(|r| r.id == movement.before.id) {
            seed.resources.push(Resource {
                id: movement.before.id,
                attacking: false,
                object: seed.game.state.objects[movement.before.id as usize].clone(),
            });
        }
        let order: Vec<usize> = if Self::entry_has_timestamp(movement) {
            vec![0]
        } else {
            vec![]
        };
        let mut result = None;
        seed.commit_projected_entries(vec![movement.clone()], &order, &mut |world| {
            result = Some(inspect(world));
            true
        });
        result
    }
    pub(super) fn entry_guard(&self, guard: StepGuard, movement: &entries::EntryMove) -> bool {
        let player = movement.controller;
        let source = movement.before.reference;
        let state = &self.game.state.players[player.index()];
        let count = |zone, owner| {
            self.resources
                .iter()
                .filter(|r| {
                    r.object.zone == zone
                        && if zone == Zone::Battlefield {
                            r.object.controller == owner
                        } else {
                            r.object.owner == owner
                        }
                })
                .count()
        };
        match guard {
            StepGuard::OpponentCastSpellWithAnyColorThisTurn(colors) => {
                self.game.opponent_cast_spell_with_any_color(player, colors)
            }
            StepGuard::OpponentPermanentDealtExcessDamageThisTurn
            | StepGuard::ControlsPermanentSubtypeAny(_)
            | StepGuard::ControlsCreatureWithStats { .. }
            | StepGuard::ControlsOtherCreatureWithoutSubtype(_)
            | StepGuard::ControlsCreaturesWithAndWithoutSubtype(_)
            | StepGuard::SourceInYourGraveyard
            | StepGuard::ControlsCreatureWithPowerAboveBase => {
                self.game
                    .step_guard_in_world(self, guard, player, source, movement.tapped)
            }
            StepGuard::SourceUnprepared => {
                let object = ability_world::CharacteristicWorld::object(self, source.card);
                object.zone == Zone::Battlefield
                    && self.reference(source.card) == source
                    && !self.game.is_prepared(source)
            }
            StepGuard::ClassLevelAtLeast(level) => {
                let object = ability_world::CharacteristicWorld::object(self, source.card);
                object.zone == Zone::Battlefield
                    && self.reference(source.card) == source
                    && object.class_level >= level
            }
            StepGuard::UnsolvedLifeGainedAtLeast(n) => {
                !self.game.case_solved(source) && self.life_gained[player.index()] >= n
            }
            StepGuard::SourceUnsolved(condition) => {
                case::is_live(self, source)
                    && !case::is_solved(self, source)
                    && self.entry_guard(*condition, movement)
            }
            StepGuard::SourceSolved => case::is_solved(self, source),
            StepGuard::AnyPlayerCombatDamageAtLeast(minimum) => {
                self.game.any_player_combat_damage_at_least(minimum)
            }
            StepGuard::SourceDeclaredAttackThisCombat => {
                self.game.declared_attack_this_combat(source)
            }
            StepGuard::SourceAttackedThisTurn => {
                self.game.state.attacked_this_turn.contains(&source)
            }
            StepGuard::DeclaredAttackSubtypesAll(subtypes) => {
                self.game.declared_attack_subtypes_all(player, subtypes)
            }
            StepGuard::Always => true,
            StepGuard::FirstCombatPhase => self.game.first_combat_phase(),
            StepGuard::NoExtraTurnBegunThisGame => !state.has_begun_extra_turn_this_game,
            StepGuard::SecondMainPhase => self.game.second_main_phase(),
            StepGuard::SourceSneakedThisTurn => self.game.source_sneaked_this_turn(source),
            StepGuard::OwnedPermanentTypePutIntoGraveyardThisTurn(kinds) => {
                self.zone_change_turn_history
                    .owned_permanent_graveyard_types[player.index()]
                    & kinds
                    != 0
            }
            StepGuard::PermanentPutIntoGraveyardThisTurn => {
                self.zone_change_turn_history.permanent_put_into_graveyard
            }
            StepGuard::PermanentLeftBattlefieldThisTurn => {
                self.permanent_left_battlefield[player.index()]
            }
            StepGuard::PermanentReturnedToYourHandThisTurn => {
                state.turn_facts.permanent_returned_to_your_hand
            }
            StepGuard::VoidActive => self.void_active_this_turn,
            StepGuard::ArtifactEnteredThisTurn => state.turn_facts.artifact_entered,
            StepGuard::EquipmentOrSpacecraftEnteredThisTurn => self
                .game
                .state
                .entered_this_turn
                .as_ref()
                .is_some_and(|rows| {
                    rows.iter()
                        .any(|entry| entry.controller == player && entry.equipment_or_spacecraft)
                }),
            StepGuard::HeroEnteredOrAttackedThisTurn => {
                state.turn_facts.hero_entered || state.turn_facts.hero_attacked
            }
            StepGuard::PlayedFromOutsideOwnHandThisTurn => {
                state.turn_facts.played_from_outside_own_hand
            }
            StepGuard::NoCardPlayedFromExileThisTurn => !state.turn_facts.played_card_from_exile,
            StepGuard::CastNoncreatureSpellThisTurn => {
                state.turn_facts.noncreature_spell_kinds != 0
            }
            StepGuard::NoSpellCastFromOwnHandThisTurn => !state.turn_facts.cast_spell_from_own_hand,
            StepGuard::CastManaValueAtLeastFourThisTurn => {
                state.turn_facts.cast_mana_value_at_least_four
            }
            StepGuard::EnchantedPlayerTurn => {
                self.reference(source.card) == source
                    && self.object(source.card).zone == Zone::Battlefield
                    && self.object(source.card).attached_to_player == Some(self.active)
            }
            StepGuard::AttachedControllerTurn => {
                steps::attached_to_player_permanent(self, source, self.active)
            }
            StepGuard::AttachedCreatureHasToxic => {
                steps::attached_creature_has_toxic(self, source, movement.attachment)
            }
            StepGuard::AttachedCreatureHasGreatestPower => {
                steps::attached_creature_has_greatest_power(self, source, movement.attachment)
            }
            StepGuard::OtherControlledCreatureWithAttachedSubtype(subtype) => {
                steps::other_controlled_creature_with_attached_subtype(
                    self, source, player, subtype,
                )
            }
            StepGuard::YourTurn => self.active == player,
            StepGuard::YourMainPhase => {
                self.active == player && matches!(self.game.state.step, Step::Main1 | Step::Main2)
            }
            StepGuard::YourCombatPhase => self.game.attacking_return_combat(player),
            StepGuard::GainedLife => self.gained_life(player),
            StepGuard::ScriedOrSurveilledThisTurn => state.scried_or_surveilled_this_turn,
            StepGuard::LoyaltyAbilityActivatedThisTurn => state.loyalty_ability_activated_this_turn,
            StepGuard::OpponentNoncombatDamageLastTurn => {
                self.game.state.players[player.other().index()].noncombat_damage_last_turn
            }
            StepGuard::NoCombatDamageSinceLastOwnTurn => !state.combat_damage_since_last_own_turn,
            StepGuard::GainedOrLostLife => self.gained_life(player) || self.lost_life(player),
            StepGuard::GainedAndLostLife => self.gained_life(player) && self.lost_life(player),
            StepGuard::Attacked => state.attacked_this_turn,
            StepGuard::CreatureDied => self.creatures_died > 0,
            StepGuard::AnyPlayerDiscardedThisTurn => self.game.any_player_discarded_this_turn(),
            StepGuard::OpponentControlledCreatureDied => {
                self.controlled_creatures_died[player.other().index()] > 0
            }
            StepGuard::OpponentLostLife => self.lost_life(player.other()),
            StepGuard::OpponentLifeLostLessThan(threshold) => {
                self.life_lost[player.other().index()] < u128::from(threshold)
            }
            StepGuard::CommittedCrimeThisTurn => state.committed_crime_this_turn,
            StepGuard::SourceSaddled => self.game.source_saddled(source),
            StepGuard::SourceEnchantedOrEquipped => self.attachment_status(source).0,
            StepGuard::CardExiledThisTurn => {
                self.game.state.cards_exiled_this_turn
                    || self.resources.iter().any(|r| {
                        r.object.zone == Zone::Exile
                            && (self.game.state.objects[r.id as usize].zone != Zone::Exile
                                || self.game.object_ref(r.id) != self.reference(r.id))
                    })
            }
            StepGuard::FaceDownCreatureEnteredThisTurn => {
                state.turn_facts.face_down_creature_entered
            }
            StepGuard::OpponentHasMoreCardsInHand => {
                count(Zone::Hand, player.other()) > count(Zone::Hand, player)
            }
            StepGuard::ControlsGreatestCreaturePower => {
                self.controls_greatest_creature_power(player)
            }
            StepGuard::OwnSourceAndNamedCreature(partner) => meld::owns_source_and_named_partner(
                self,
                source,
                player,
                partner.name(),
                crate::cards::MeldCondition::OwnedPair(PermanentType::Creature),
            ),
            StepGuard::OwnSourceAndNamedPermanent { partner, kind } => {
                meld::owns_source_and_named_partner(
                    self,
                    source,
                    player,
                    partner.name(),
                    crate::cards::MeldCondition::OwnedPair(kind),
                )
            }
            StepGuard::OpponentControlsMoreCreatures => {
                let creatures = |p| {
                    self.resources
                        .iter()
                        .filter(|r| {
                            r.object.zone == Zone::Battlefield
                                && r.object.controller == p
                                && CharacteristicWorld::kinds(self, r.id) & 1 != 0
                        })
                        .count()
                };
                creatures(player.other()) > creatures(player)
            }
            StepGuard::AnyPlayerControlsNoCreatures => {
                [Player::P0, Player::P1].into_iter().any(|player| {
                    !self.resources.iter().any(|r| {
                        r.object.zone == Zone::Battlefield
                            && r.object.controller == player
                            && CharacteristicWorld::kinds(self, r.id) & 1 != 0
                    })
                })
            }
            StepGuard::SourceHasCounters
            | StepGuard::SourceKeyword { .. }
            | StepGuard::OpponentControlsNoCounter(_)
            | StepGuard::ImpendingHasTimeCounters => {
                self.game
                    .step_guard_in_world(self, guard, player, source, movement.before.tapped)
            }
            StepGuard::SourceTapped | StepGuard::SourceUntapped => {
                self.game
                    .step_guard_in_world(self, guard, player, source, movement.before.tapped)
            }
            StepGuard::SourceEnteredThisTurn(entered) => {
                CharacteristicWorld::entered_this_turn(self, source) == entered
            }
            StepGuard::SourceReceivedCounterThisTurn => counter_placement_history::any_placed(
                &self.counter_placement_history,
                source,
                player,
            ),
            StepGuard::ReceivedPlusOneCounterOnPermanentThisTurn => {
                self.plus_one_counter_recipients[player.index()]
            }
            StepGuard::PutCounterOnCreatureThisTurn => {
                counter_placement_history::placed_on_creature(
                    &self.counter_placement_history,
                    player,
                )
            }
            StepGuard::SourceCreature | StepGuard::SourceNoncreature => {
                self.reference(source.card) == source
                    && self.object(source.card).zone == Zone::Battlefield
                    && (CharacteristicWorld::kinds(self, source.card) & 1 != 0)
                        == (guard == StepGuard::SourceCreature)
            }
            StepGuard::SourcePowerAtLeast(n) => {
                self.reference(source.card) == source
                    && self.object(source.card).zone == Zone::Battlefield
                    && self.power(source.card) >= i128::from(n)
            }
            StepGuard::SourceToughnessAtMost(n) => {
                self.reference(source.card) == source
                    && self.object(source.card).zone == Zone::Battlefield
                    && characteristic_query::CharacteristicQuery::in_world(self)
                        .stats(source.card)
                        .toughness
                        <= i128::from(n)
            }
            StepGuard::Outlaw => self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == player
                    && crate::cards::OUTLAW_SUBTYPES
                        .iter()
                        .any(|s| self.subtypes(r.id).has(r.object.card, s))
            }),
            StepGuard::Expression {
                value,
                minimum,
                maximum,
            } => {
                let v = self.game.stat_value_in_world(self, value, source, player);
                minimum.is_none_or(|n| v >= n) && maximum.is_none_or(|n| v <= n)
            }
            StepGuard::LandEnteredAndPrimeLandCount => self.game.step_guard_in_world(
                self,
                guard,
                player,
                source,
                self.object(source.card).tapped,
            ),
            StepGuard::Threshold {
                value,
                minimum,
                maximum,
            } => {
                let creatures = || {
                    self.resources.iter().filter(move |r| {
                        r.object.zone == Zone::Battlefield
                            && r.object.controller == player
                            && CharacteristicWorld::kinds(self, r.id) & 1 != 0
                    })
                };
                let v = match value {
                    StepValue::Life => Some(self.life(player)),
                    StepValue::Hand => Some(count(Zone::Hand, player) as i128),
                    StepValue::SpellsCast => Some(i128::from(state.spells_cast_this_turn)),
                    StepValue::Creatures => Some(creatures().count() as i128),
                    StepValue::ControlledCreaturesWithKeyword(keyword) => {
                        let query = characteristic_query::CharacteristicQuery::in_world(self);
                        Some(
                            creatures()
                                .filter(|r| query.keywords(r.id).contains(keyword))
                                .count() as i128,
                        )
                    }
                    StepValue::TappedCreatures => {
                        Some(creatures().filter(|r| r.object.tapped).count() as i128)
                    }
                    StepValue::CardsDiscardedThisTurn => {
                        Some(i128::from(state.cards_discarded_this_turn))
                    }
                    StepValue::ControlledCreaturesWithToughnessGreaterThanPower => Some(
                        characteristic_query::CharacteristicQuery::in_world(self)
                            .creatures_with_toughness_above_power(player)
                            as i128,
                    ),
                    StepValue::ControlledCreaturePowerAtMost { maximum, other } => Some(
                        characteristic_query::CharacteristicQuery::in_world(self)
                            .controlled_creature_power_count(
                                player,
                                other.then_some(source),
                                ..=i128::from(maximum),
                            ) as i128,
                    ),
                    StepValue::EnchantedCreatures => Some(
                        creatures()
                            .filter(|r| {
                                self.attachment_sources().iter().any(|&id| {
                                    self.object(id).zone == Zone::Battlefield
                                        && self.is_aura(id)
                                        && self.object(id).attached_to == Some(self.reference(r.id))
                                })
                            })
                            .count() as i128,
                    ),
                    StepValue::Lands => Some(
                        self.resources
                            .iter()
                            .filter(|r| {
                                r.object.zone == Zone::Battlefield
                                    && r.object.controller == player
                                    && CharacteristicWorld::kinds(self, r.id) & 2 != 0
                            })
                            .count() as i128,
                    ),
                    StepValue::GreatestCreaturePower => creatures().map(|r| self.power(r.id)).max(),
                    StepValue::GreatestOtherCreaturePower => creatures()
                        .filter(|r| self.reference(r.id) != source)
                        .map(|r| self.power(r.id))
                        .max(),
                    StepValue::TotalCreaturePower => Some(
                        creatures()
                            .map(|r| self.power(r.id))
                            .try_fold(0i128, i128::checked_add)
                            .capacity("entry power exhausted"),
                    ),
                    StepValue::TotalCreatureToughness => Some(
                        creatures()
                            .map(|r| {
                                characteristic_query::CharacteristicQuery::in_world(self)
                                    .stats(r.id)
                                    .toughness
                            })
                            .try_fold(0i128, i128::checked_add)
                            .capacity("entry toughness exhausted"),
                    ),
                };
                v.is_some_and(|v| minimum.is_none_or(|n| v >= n) && maximum.is_none_or(|n| v <= n))
            }
        }
    }
    fn entry_counters(&self, m: &entries::EntryMove) -> Counters {
        if m.destination != Zone::Battlefield {
            return Counters::default();
        }
        let Some(card) = m.intrinsic_entry_card() else {
            return m.abilityless_entry_counters();
        };
        let mut counters = Game::copiable_entry_counters(&m.before);
        if m.battle_protector.is_none() {
            counters.remove(CounterKind::Defense, card.printed_defense());
        }
        if let Some((kind, max)) = card.x_complement_entry_counters() {
            counters.add(kind, u64::from(max.saturating_sub(m.x)));
        }
        for rule in card.entry_counter_rules() {
            if !self.entry_guard(rule.guard, m) {
                continue;
            }
            let amount = match rule.amount {
                EntryCounterAmount::ControlledCreatureDeaths => {
                    self.controlled_creatures_died[m.controller.index()]
                }
                EntryCounterAmount::GreatestOtherCreaturePower => self
                    .resources
                    .iter()
                    .filter(|r| {
                        r.object.zone == Zone::Battlefield
                            && r.object.controller == m.controller
                            && r.id != m.before.id
                            && CharacteristicWorld::kinds(self, r.id) & 1 != 0
                    })
                    .map(|r| self.power(r.id))
                    .max()
                    .unwrap_or(0)
                    .max(0)
                    .try_into()
                    .capacity("entry power exhausted"),
                EntryCounterAmount::ColorsSpent => m
                    .cast_payment
                    .map_or(0, |p| (0..5).filter(|&i| p[i] > 0).count() as u64),
                EntryCounterAmount::ColorsSpentKind(kind) => {
                    counters.add(
                        kind,
                        m.cast_payment
                            .map_or(0, |p| (0..5).filter(|&i| p[i] > 0).count() as u64),
                    );
                    continue;
                }
                EntryCounterAmount::CastPayment(quantity) => quantity.counters(m.cast_payment),
                EntryCounterAmount::ManaSpent => m
                    .cast_payment
                    .map_or(0, |mana| mana.into_iter().map(u64::from).sum()),
                EntryCounterAmount::PerConvokingCreature(n) => m
                    .convokers
                    .as_ref()
                    .map_or(0, |objects| objects.len() as u64)
                    .checked_mul(u64::from(n))
                    .capacity("entry counter amount exhausted"),
                EntryCounterAmount::IfEscaped { escaped, otherwise } => {
                    u64::from(if m.cast_event.as_ref().is_some_and(|cast| cast.escaped) {
                        escaped
                    } else {
                        otherwise
                    })
                }
                EntryCounterAmount::IfNotCastOrZero(n) => {
                    if m.cast_payment.is_none_or(|p| p == [0; 6]) {
                        u64::from(n)
                    } else {
                        0
                    }
                }
                EntryCounterAmount::Fixed(n) => u64::from(n),
                EntryCounterAmount::ChosenX(kind) => {
                    counters.add(kind, u64::from(m.x));
                    continue;
                }
                EntryCounterAmount::FixedCounters(amounts) => {
                    for &(kind, amount) in amounts {
                        counters.add(kind, amount);
                    }
                    continue;
                }
                EntryCounterAmount::WebSlingingReturnedManaValue => m
                    .cast_event
                    .as_ref()
                    .and_then(|cast| cast.web_slinging_return_mana_value)
                    .unwrap_or(0),
                EntryCounterAmount::StatIfKicked(_) if m.kicker_count == 0 => continue,
                EntryCounterAmount::Stat(value)
                | EntryCounterAmount::StatIfKicked(value)
                | EntryCounterAmount::NamedStat { value, .. } => {
                    let amount = u64::try_from(
                        self.game
                            .stat_value_in_world(self, value, m.before.reference, m.controller)
                            .max(0),
                    )
                    .capacity("entry counter amount exhausted");
                    if let EntryCounterAmount::NamedStat { kind, .. } = rule.amount {
                        counters.add(kind, amount);
                        continue;
                    }
                    amount
                }
            };
            counters.add(CounterKind::PlusOne, amount);
        }
        counters.add(CounterKind::PlusOne, entry_devour::entry_counters(m));
        if let Some(spec) = card.entry_exile_counters()
            && let Some(preparation) = &m.exile_preparation
        {
            counters.add(
                spec.kind,
                (preparation.exiled.len() as u64)
                    .checked_mul(u64::from(spec.per_card))
                    .capacity("entry exile counters"),
            );
        }
        if m.cast_origin.is_some() {
            for &(kind, n) in card.cast_entry_counters() {
                counters.add(kind, n)
            }
        }
        if m.cast_origin == Some(Zone::Graveyard) {
            for &(kind, n) in card.graveyard_cast_entry_counters() {
                counters.add(kind, n)
            }
        }
        for (kind, n) in m.surrounding_entry_counters() {
            counters.add(kind, n)
        }
        if m.cast_origin == Some(Zone::Hand) {
            for &(kind, n) in card.hand_cast_entry_counters() {
                counters.add(kind, n)
            }
        }
        if card.x_entry_counters() {
            counters.add(CounterKind::PlusOne, u64::from(m.x))
        }
        if m.kicker_count > 0 {
            counters.add(
                CounterKind::PlusOne,
                u64::from(card.kicked_entry_counters()) * u64::from(m.kicker_count),
            )
        }
        counters
    }
    fn entry_tapped(&self, m: &entries::EntryMove) -> bool {
        let owner = m.controller;
        let land_count = || {
            self.resources
                .iter()
                .filter(|r| {
                    r.id != m.before.id
                        && r.object.zone == Zone::Battlefield
                        && r.object.controller == owner
                        && CharacteristicWorld::kinds(self, r.id) & 2 != 0
                })
                .count()
        };
        match m.intrinsic_entry_tapped() {
            EntryTapped::Never
            | EntryTapped::PayLife(_)
            | EntryTapped::UnlessBehold(_)
            | EntryTapped::UnlessRevealOrControlSubtype(_)
            | EntryTapped::UnlessRevealEitherSubtype(..) => false,
            EntryTapped::Always => true,
            EntryTapped::ChosenXAtMost(n) => m.x <= n,
            EntryTapped::OpponentsTurn => owner != self.active,
            EntryTapped::DuringFirstThreeTurns => {
                owner != self.active
                    || !(1..=3).contains(&self.game.state.players[owner.index()].turns_started)
            }
            EntryTapped::UnlessLowLife => [Player::P0, Player::P1]
                .into_iter()
                .all(|p| self.life(p) > 13),
            EntryTapped::UnlessAtMostTwo => land_count() > 2,
            EntryTapped::IfOtherLandsAtLeast(minimum) => land_count() >= usize::from(minimum),
            EntryTapped::UnlessAtLeastTwo => land_count() < 2,
            EntryTapped::UnlessBasic => !self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == owner
                    && r.object.card.is_basic_land()
                    && CharacteristicWorld::kinds(self, r.id) & 2 != 0
            }),
            EntryTapped::UnlessControlsEitherSubtype(first, second) => {
                !self.resources.iter().any(|r| {
                    r.object.zone == Zone::Battlefield
                        && r.object.controller == owner
                        && (self.subtypes(r.id).has(r.object.card, first)
                            || self.subtypes(r.id).has(r.object.card, second))
                })
            }
            EntryTapped::UnlessControlsLegendaryCreatureOfColor(color) => !self
                .resources
                .iter()
                .any(|r| entry_tap::qualifying_legendary_creature(self, r.id, owner, color)),
            EntryTapped::UnlessControlsSubtypeCount { subtype, minimum } => {
                entry_tap::below_subtype_count(
                    self,
                    self.resources.iter().map(|r| r.id),
                    m.before.id,
                    owner,
                    subtype,
                    minimum,
                )
            }
            EntryTapped::UnlessControlsSubtype(subtype) => !self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == owner
                    && self.subtypes(r.id).has(r.object.card, subtype)
            }),
            EntryTapped::UnlessPlaneswalker => !self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == owner
                    && CharacteristicWorld::kinds(self, r.id) & 64 != 0
            }),
            EntryTapped::UnlessPlainsOrIsland => !self.resources.iter().any(|r| {
                r.object.zone == Zone::Battlefield
                    && r.object.controller == owner
                    && (self.subtypes(r.id).has(r.object.card, "Plains")
                        || self.subtypes(r.id).has(r.object.card, "Island"))
            }),
        }
    }
    fn initialize_entry_tap(&self, m: &mut entries::EntryMove) -> Vec<entry_tap::EntryTapEffect> {
        let mut effects = Vec::new();
        let subtype_rules = entry_tap::subtype_entry_tap_needed(self);
        let preview = if subtype_rules || m.requires_characteristic_preview(self) {
            self.preview_entry_view(&m.replacement_preview())
        } else {
            None
        };
        let kinds = preview
            .as_ref()
            .map_or_else(|| m.entry_kinds(), |view| view.kinds);
        for source in
            entry_tap::controlled_creature_attacking_entry_sources(self, m.controller, kinds)
        {
            m.attacking_entry_creature = true;
            if m.attacking.is_none() {
                m.choose_attacking_defender = true;
            }
            effects.push(entry_tap::EntryTapEffect {
                source,
                intrinsic: false,
                kind: entry_tap::EntryTapKind::Tapped,
            });
        }
        for &id in self.static_sources() {
            let o = self.object(id);
            if o.zone == Zone::Battlefield
                && o.controller == m.controller
                && o.card.controlled_entry_untapped() & kinds != 0
                && self.fragment_available(id, |f| {
                    matches!(
                        f,
                        crate::cards::StaticAbilityFragment::ControlledEntryUntapped
                    )
                })
            {
                effects.push(entry_tap::EntryTapEffect {
                    source: self.reference(id),
                    intrinsic: false,
                    kind: entry_tap::EntryTapKind::Untapped,
                });
            }
        }
        effects.extend(entry_tap::turn_land_tap_effects(self, m.controller, kinds));
        let tapped = self
            .static_sources()
            .iter()
            .copied()
            .filter(|&id| {
                entry_tap::external_tap_provider(
                    self,
                    id,
                    m.controller,
                    kinds,
                    m.before.card.is_basic_land(),
                    m.entry_snow(preview.as_ref()),
                ) || (subtype_rules
                    && preview.as_ref().is_some_and(|view| {
                        entry_tap::subtype_entry_tap_provider(self, id, Some(view))
                    }))
            })
            .collect::<Vec<_>>();
        if effects.is_empty() && entry_tap::reveal_effect(m.intrinsic_entry_tapped()).is_none() {
            m.tapped |= self.entry_tapped(m) || !tapped.is_empty();
            return effects;
        }
        for id in tapped {
            effects.push(entry_tap::EntryTapEffect {
                source: self.reference(id),
                intrinsic: false,
                kind: entry_tap::EntryTapKind::Tapped,
            });
        }
        if self.entry_tapped(m) {
            effects.push(entry_tap::EntryTapEffect {
                source: m.before.reference,
                intrinsic: true,
                kind: entry_tap::EntryTapKind::Tapped,
            });
        }
        if m.life_paid.is_none()
            && let EntryTapped::PayLife(n) = m.intrinsic_entry_tapped()
        {
            effects.push(entry_tap::EntryTapEffect {
                source: m.before.reference,
                intrinsic: true,
                kind: entry_tap::EntryTapKind::PayLife(n),
            });
        }
        if m.early_entry_choice.is_none()
            && m.face_down.is_none()
            && let Some(kind) = entry_tap::reveal_effect(m.intrinsic_entry_tapped())
        {
            effects.push(entry_tap::EntryTapEffect {
                source: m.before.reference,
                intrinsic: true,
                kind,
            });
        }
        effects
    }
    pub(super) fn visit_entry_moves(
        &self,
        mut moves: Vec<entries::EntryMove>,
        initial: bool,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if !moves.is_empty() && auto_tap::limits::active() {
            // A real return can require choosing replacements, copies,
            // counters and an entry order. An unrelated link is harmless.
            auto_tap::limits::hand_off();
        }
        let initial = initial || actual.is_some_and(|batch| batch.copying);
        let actual = actual.filter(|batch| !batch.copying);
        for movement in &mut moves {
            movement.apply_entry_prohibitions(self);
            movement.refresh_printed_land_abilities(self, |m| {
                self.preview_entry_view(&m.replacement_preview())
            });
        }
        if next_entry_copies::current_index(self, &moves, self.active, |m| {
            self.preview_entry_view(m)
        })
        .is_some()
        {
            let mut choices = Vec::new();
            return self.visit_entry_copy_choices(moves, &mut choices, &mut |moves| {
                self.visit_entry_moves(moves, initial, actual, emit)
            });
        }
        if next_entry_copies::any_used(self, &moves) {
            let mut after = self.clone();
            after.prepare_entry_projection();
            next_entry_copies::retire_used(
                &mut after.entry_projection.as_mut().unwrap().roles,
                &moves,
            );
            return after.visit_entry_moves(moves, initial, actual, emit);
        }
        for movement in &mut moves {
            movement.apply_daybound_entry(
                self.day_night,
                self.object(movement.before.id).is_card(),
                |entry| {
                    self.preview_entry_view(&entry.replacement_preview())
                        .is_none_or(|view| view.printed_abilities_available())
                },
            );
            movement.establishes_day = self.day_night.is_none()
                && movement.establishes_day_on_entry(|entry| self.preview_entry_view(entry));
        }
        if initial
            && let Some(index) = moves.iter().position(|movement| {
                movement.early_entry_choice == Some(entry_tap::EarlyEntryChoice::Selected)
            })
        {
            return self.visit_selected_observable_entry_effect(moves, index, actual, emit);
        }
        if initial
            && moves.iter().any(|m| m.is_uncast_card_entry(self))
            && self.exiles_uncast_creature_entries()
        {
            use entry_devour::EntryReplacementEffectKind;
            let selected = moves
                .iter()
                .position(|movement| movement.entry_replacement_selected);
            if let Some(index) = selected {
                let movement = &moves[index];
                if !(entry_devour::needs_devour(movement) && movement.devour_preparation.is_some())
                    && self.projected_entry_replacement_entrant_kind(&moves, index, movement)
                        == Some(EntryReplacementEffectKind::Exile)
                {
                    self.exile_projected_entry(&mut moves[index]);
                    return self.visit_entry_moves(moves, initial, actual, emit);
                }
            } else if moves.len() > 1 {
                let group = entry_devour::replacement_entrant_group(
                    &moves,
                    self.active,
                    |index, movement| {
                        self.projected_entry_replacement_entrant_kind(&moves, index, movement)
                    },
                );
                if !group.is_empty() {
                    return group.into_iter().any(|index| {
                        let mut next = moves.clone();
                        next[index].entry_replacement_selected = true;
                        self.visit_entry_moves(next, initial, actual, emit)
                    });
                }
            }
            let pending_devour = moves.iter().any(entry_devour::needs_devour);
            let next_devour = entry_devour::selection_index(&moves, self.active);
            let order = |index: usize| {
                (
                    !moves[index].entry_replacement_selected,
                    moves[index].controller != self.active,
                    index,
                )
            };
            let observable_choice = moves
                .iter()
                .enumerate()
                .filter(|(index, movement)| {
                    selected.is_none_or(|selected| selected == *index)
                        && (!pending_devour
                            || next_devour.is_some_and(|later| order(*index) < order(later)))
                        && movement.is_uncast_card_entry(self)
                        && movement.early_entry_choice.is_none()
                        && entry_tap::ObservableEntryEffect::for_move(movement)
                            .is_some_and(|effect| effect.is_available(self, movement))
                        && self.projected_uncast_entry_is_creature(movement)
                        && self
                            .preview_entry_view(&movement.replacement_preview())
                            .is_some_and(|view| view.printed_abilities_available())
                })
                .min_by_key(|(index, movement)| (movement.controller != self.active, *index))
                .map(|(index, _)| index);
            if let Some(index) = observable_choice {
                let mut redirected = moves.clone();
                self.exile_projected_entry(&mut redirected[index]);
                if self.visit_entry_moves(redirected, initial, actual, emit) {
                    return true;
                }
                moves[index].early_entry_choice = Some(entry_tap::EarlyEntryChoice::Selected);
                return self.visit_selected_observable_entry_effect(moves, index, actual, emit);
            }
            if !pending_devour {
                for movement in &mut moves {
                    if movement.is_uncast_card_entry(self)
                        && self.projected_uncast_entry_is_creature(movement)
                    {
                        self.exile_projected_entry(movement);
                    }
                }
            }
        }
        if moves.iter().any(entry_exiles::needs_exile) {
            return self.visit_entry_exile_choices(moves, &mut |world, moves| {
                world.visit_entry_moves(moves, initial, actual, emit)
            });
        }
        if moves.iter().any(entry_devour::needs_devour) {
            return self.visit_entry_devour_choices(moves, &mut |world, moves| {
                world.visit_entry_moves(moves, initial, actual, emit)
            });
        }
        let mut taps = actual.map_or_else(Vec::new, |b| b.tap_events[b.tap_next..].to_vec());
        if initial {
            for (index, m) in moves.iter_mut().enumerate() {
                m.prevent_battle_entry_attachment();
                if m.skipped {
                    continue;
                }
                m.choose_battle_protector();
                if m.before.kinds & crate::cards::BATTLE_KIND != 0
                    && let Some(view) = self.preview_entry_view(m)
                {
                    m.choose_projected_battle_protector(view.kinds, view.has_subtype("Siege"));
                }
                m.qualify_effect_counter(self, |m| {
                    self.preview_entry_view(&m.replacement_preview())
                });
                m.counters = self.entry_counters(m);
                if m.destination == Zone::Battlefield {
                    entry_choices::reapply_early_value_counters(self, m);
                    entry_tap::ObservableEntryEffect::apply_completed_reveal(m);
                    if m.early_entry_choice.is_none()
                        && let Some(reveal) = entry_tap::EntryReveal::counter_for(m)
                        && self
                            .preview_entry_view(&m.replacement_preview())
                            .is_none_or(|v| v.printed_abilities_available())
                    {
                        taps.push(entry_tap::EntryTapEvent {
                            index,
                            effects: Vec::new(),
                            payment: None,
                            reveal: Some(reveal),
                        });
                    }
                    let effects = self.initialize_entry_tap(m);
                    if !effects.is_empty() {
                        taps.push(entry_tap::EntryTapEvent {
                            index,
                            effects,
                            payment: None,
                            reveal: None,
                        });
                    }
                }
            }
        }
        self.visit_entry_taps(moves, taps, 0, actual, emit)
    }
    fn visit_selected_observable_entry_effect(
        &self,
        moves: Vec<entries::EntryMove>,
        index: usize,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        use entry_tap::{EarlyEntryChoice, ObservableEntryEffect};
        let movement = &moves[index];
        match ObservableEntryEffect::for_move(movement).expect("selected observable entry effect") {
            ObservableEntryEffect::Reveal(reveal) => {
                let (options, already_controls) = reveal.options(self, movement, &moves);
                for satisfied in [already_controls, true] {
                    if satisfied && !already_controls && options.is_empty() {
                        continue;
                    }
                    let mut next = moves.clone();
                    next[index].early_entry_choice = Some(EarlyEntryChoice::Finished(satisfied));
                    if self.visit_entry_moves(next, true, actual, emit) {
                        return true;
                    }
                    if already_controls {
                        break;
                    }
                }
                false
            }
            ObservableEntryEffect::Value(EntryChoiceKind::RandomNumberRange {
                minimum,
                maximum,
            }) => {
                let mut world = self.clone();
                let mut next = moves;
                next[index].choice = Some(world.sample_projected_entry(minimum, maximum));
                next[index].early_entry_choice = Some(EarlyEntryChoice::ValueFinished);
                world.visit_entry_moves(next, true, actual, emit)
            }
            ObservableEntryEffect::Value(kind) => {
                // A hand look changes information, not the funding world.
                self.projected_entry_value_choices(kind, movement)
                    .into_iter()
                    .any(|value| {
                        let mut next = moves.clone();
                        next[index].choice = Some(value);
                        next[index].early_entry_choice = Some(EarlyEntryChoice::ValueFinished);
                        self.visit_entry_moves(next, true, actual, emit)
                    })
            }
            ObservableEntryEffect::PayLife(cost) => {
                for pay in [false, true] {
                    if pay && self.life(movement.controller) < i128::from(cost) {
                        continue;
                    }
                    let mut next = moves.clone();
                    next[index].early_entry_choice = Some(EarlyEntryChoice::Finished(pay));
                    next[index].life_paid = Some(pay);
                    next[index].tapped |= !pay;
                    if self.visit_life_payment(
                        movement.controller,
                        if pay { i128::from(cost) } else { 0 },
                        &moves,
                        &mut |world| world.visit_entry_moves(next.clone(), true, actual, emit),
                    ) {
                        return true;
                    }
                }
                false
            }
        }
    }

    fn sample_projected_entry(&mut self, minimum: u16, maximum: u16) -> EntryChoiceValue {
        self.prepare_entry_projection();
        entry_choices::sample_entry_number(
            &mut self.entry_projection.as_mut().unwrap().rng,
            minimum,
            maximum,
        )
    }

    fn visit_entry_taps(
        &self,
        moves: Vec<entries::EntryMove>,
        taps: Vec<entry_tap::EntryTapEvent>,
        at: usize,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let Some(event) = taps.get(at) else {
            // The live entry queue is APNAP even if the zone-change batch is
            // stored in a different order. Keep its order for the final commit.
            let mut projected = None;
            let mut moves = moves;
            for player in [self.active, self.active.other()] {
                for movement in &mut moves {
                    if movement.controller == player
                        && !movement.skipped
                        && movement.destination == Zone::Battlefield
                        && movement.choice.is_none()
                        && let Some(EntryChoiceKind::RandomNumberRange { minimum, maximum }) =
                            movement.intrinsic_entry_choice()
                    {
                        let world = projected.get_or_insert_with(|| self.clone());
                        movement.set_entry_choice(world.sample_projected_entry(minimum, maximum));
                    }
                }
            }
            return projected
                .as_ref()
                .unwrap_or(self)
                .visit_entry_values(moves, 0, actual, emit);
        };
        if moves[event.index].choice.is_none()
            && moves[event.index].intrinsic_entry_choice() == Some(EntryChoiceKind::BasicLandType)
        {
            for kind in crate::cards::BasicLandType::ALL {
                let mut next = moves.clone();
                next[event.index].choice = Some(EntryChoiceValue::BasicLandType(kind));
                if self.visit_entry_taps(next, taps.clone(), at, actual, emit) {
                    return true;
                }
            }
            return false;
        }
        if let Some(rule) = event.reveal {
            let (candidates, already_controls) = rule.options(self, &moves[event.index], &moves);
            for pay in [false, true] {
                if pay && candidates.is_empty() {
                    continue;
                }
                let mut next = moves.clone();
                rule.apply(&mut next[event.index], pay || already_controls);
                let mut events = taps.clone();
                events[at].reveal = None;
                if self.visit_entry_taps(next, events, at, actual, emit) {
                    return true;
                }
            }
            return false;
        }
        if let Some(cost) = event.payment {
            for pay in [false, true] {
                let m = &moves[event.index];
                if pay && self.life(m.controller) < i128::from(cost) {
                    continue;
                }
                let mut next = moves.clone();
                next[event.index].life_paid = Some(pay);
                next[event.index].tapped |= !pay;
                let mut events = taps.clone();
                events[at].payment = None;
                if self.visit_life_payment(
                    m.controller,
                    if pay { i128::from(cost) } else { 0 },
                    &moves,
                    &mut |w| w.visit_entry_taps(next.clone(), events.clone(), at, actual, emit),
                ) {
                    return true;
                }
            }
            return false;
        }
        if event.effects.is_empty() {
            return self.visit_entry_taps(moves, taps, at + 1, actual, emit);
        }
        for index in 0..event.effects.len() {
            let mut next = moves.clone();
            let mut events = taps.clone();
            let effect = events[at].effects.remove(index);
            match effect.kind {
                entry_tap::EntryTapKind::Tapped => next[event.index].tapped = true,
                entry_tap::EntryTapKind::Untapped => next[event.index].tapped = false,
                entry_tap::EntryTapKind::PayLife(n) => events[at].payment = Some(n),
                entry_tap::EntryTapKind::Behold(s) => {
                    events[at].reveal = Some(entry_tap::EntryReveal::Behold(s))
                }
                entry_tap::EntryTapKind::RevealOrControl(s) => {
                    events[at].reveal = Some(entry_tap::EntryReveal::RevealOrControl(s))
                }
                entry_tap::EntryTapKind::RevealEitherSubtype(a, b) => {
                    events[at].reveal = Some(entry_tap::EntryReveal::RevealEitherSubtype(a, b))
                }
            }
            if self.visit_entry_taps(next, events, at, actual, emit) {
                return true;
            }
        }
        false
    }
    pub(super) fn visit_life_payment(
        &self,
        player: Player,
        amount: i128,
        entering: &[entries::EntryMove],
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if amount == 0 {
            return emit(self);
        }
        let applies = self.life_replacement_possible
            && self.static_sources().iter().copied().any(|id| {
                let source = self.object(id);
                source.zone == Zone::Battlefield
                    && source.controller == player
                    && self.printed_abilities_available(id)
                    && source.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                            )
                        })
                    })
            });
        if applies {
            if auto_tap::limits::active() {
                auto_tap::limits::hand_off();
            }
            let library = self.game.state.players[player.index()]
                .library
                .iter()
                .rev()
                .copied()
                .filter(|&id| {
                    let object = self.object(id);
                    object.zone == Zone::Library && object.is_card()
                })
                .map(|id| self.reference(id));
            if let Some(cards) = entries::life_replacement_exile_cards(
                library,
                usize::try_from(amount).unwrap_or(usize::MAX),
                entering,
            ) {
                if !cards.is_empty() {
                    return self.cost_departures(&cards, Zone::Exile, emit);
                }
                return emit(self);
            }
        }
        if self.life_replacement_possible
            && self.static_sources().iter().any(|&id| {
                self.object(id).controller == player
                    && life_loss::provides_transform(self.definition(id))
            })
        {
            let game = self.projected_event_game();
            return game.visit_projected_event(
                &|branch| branch.lose_life(player, amount),
                &mut |branch| {
                    branch.outcome().is_none() && emit(&self.after_projected_event(branch))
                },
            );
        }
        let mut world = self.clone();
        world.pay_ordinary_projected_life(player, amount);
        emit(&world)
    }

    #[cfg(feature = "test-support")]
    pub(super) fn pay_projected_life(
        &mut self,
        player: Player,
        amount: i128,
        entering: &[entries::EntryMove],
    ) {
        let mut result = None;
        self.visit_life_payment(player, amount, entering, &mut |world| {
            result = Some(world.clone());
            true
        });
        *self = result.expect("deterministic projected life payment");
    }

    pub(super) fn pay_ordinary_projected_life(&mut self, player: Player, amount: i128) {
        if amount == 0 {
            return;
        }
        let amount = life_loss::replacement_amount(self, player, amount);
        let lost = &mut self.life_lost[player.index()];
        *lost = lost
            .checked_add(amount as u128)
            .capacity("life lost this turn representation exhausted");
        if player == self.actor {
            self.life -= amount
        } else {
            self.other_life -= amount
        }
    }
    fn projected_entry_card_names(&self, kind: EntryChoiceKind) -> Vec<EntryChoiceValue> {
        // Names absent from this world are equivalent for cost completion.
        let mut unmatched = false;
        crate::CardName::all()
            .filter(|&name| kind.matches(EntryChoiceValue::CardName(name)))
            .filter(|&name| {
                let present = self.resources.iter().any(|r| name.matches(self.name(r.id)));
                let include = present || !unmatched;
                unmatched |= !present;
                include
            })
            .map(EntryChoiceValue::CardName)
            .collect()
    }

    fn projected_entry_value_choices(
        &self,
        kind: EntryChoiceKind,
        m: &entries::EntryMove,
    ) -> Vec<EntryChoiceValue> {
        let mut choices = Vec::new();
        match kind {
            crate::cards::EntryChoiceKind::NamedModes(names) => {
                choices.extend(names.iter().enumerate().map(|(index, _)| {
                    EntryChoiceValue::NamedMode(u16::try_from(index).expect("bounded entry modes"))
                }))
            }
            EntryChoiceKind::RandomNumberRange { .. } => unreachable!("automatic entry choice"),
            crate::cards::EntryChoiceKind::NumberRange { minimum, maximum } => {
                choices.extend((minimum..=maximum).map(EntryChoiceValue::Number));
            }
            crate::cards::EntryChoiceKind::AnyCardType => {
                choices
                    .extend(crate::cards::CardTypeChoice::all().map(EntryChoiceValue::AnyCardType));
            }
            crate::cards::EntryChoiceKind::NoncreatureCardTypeAfterOpponentHand
            | crate::cards::EntryChoiceKind::NonlandNoncreatureCardType => {
                choices.extend(kind.card_type_choices().map(EntryChoiceValue::CardType));
            }
            crate::cards::EntryChoiceKind::ManaValueParity => choices.extend(
                [ManaValueParity::Odd, ManaValueParity::Even]
                    .into_iter()
                    .map(EntryChoiceValue::ManaValueParity),
            ),
            crate::cards::EntryChoiceKind::Color => choices.extend(
                crate::cards::ChoiceColor::ALL
                    .into_iter()
                    .map(EntryChoiceValue::Color),
            ),
            crate::cards::EntryChoiceKind::BasicLandType => choices.extend(
                crate::cards::BasicLandType::ALL
                    .into_iter()
                    .map(EntryChoiceValue::BasicLandType),
            ),
            crate::cards::EntryChoiceKind::PlaneswalkerType => choices.extend(
                crate::cards::PlaneswalkerType::all().map(EntryChoiceValue::PlaneswalkerType),
            ),
            crate::cards::EntryChoiceKind::CreatureType
            | crate::cards::EntryChoiceKind::CreatureTypes(_) => {
                choices.extend(kind.creature_type_names().unwrap().iter().map(|name| {
                    EntryChoiceValue::CreatureType(
                        crate::cards::CreatureType::from_name(name).unwrap(),
                    )
                }))
            }
            crate::cards::EntryChoiceKind::OtherControlledCreature => {
                choices.extend(
                    entry_choices::other_controlled_creatures(
                        self,
                        m.before.reference,
                        m.controller,
                    )
                    .map(EntryChoiceValue::Object),
                );
            }
            crate::cards::EntryChoiceKind::OptionalNonlandPermanent => {
                choices.push(EntryChoiceValue::Declined);
                choices.extend(
                    entry_choices::nonland_permanents(self, m.before.reference)
                        .map(EntryChoiceValue::Object),
                );
            }
            crate::cards::EntryChoiceKind::LandCardName => {
                choices.extend(crate::CardName::lands().map(EntryChoiceValue::CardName));
            }
            crate::cards::EntryChoiceKind::CardName
            | crate::cards::EntryChoiceKind::NonlandCardName
            | crate::cards::EntryChoiceKind::NonbasicCardName
            | crate::cards::EntryChoiceKind::CardNameAfterOpponentHand => {
                choices.extend(self.projected_entry_card_names(kind));
            }
        }
        choices
    }

    fn visit_entry_values(
        &self,
        moves: Vec<entries::EntryMove>,
        at: usize,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let Some(m) = moves.get(at) else {
            if actual.is_some_and(|batch| batch.entry_bonuses_ready) {
                return self.visit_entry_counter_rows(moves, actual, emit);
            }
            return self.visit_entry_riot(moves, 0, riot::grants_riot(self), actual, emit);
        };
        if m.skipped || m.destination != Zone::Battlefield {
            return self.visit_entry_values(moves, at + 1, actual, emit);
        }
        if let Some(kind) = m.intrinsic_entry_choice()
            && m.choice.is_none()
        {
            let choices = self.projected_entry_value_choices(kind, m);
            let skip_unavailable =
                kind == EntryChoiceKind::OtherControlledCreature && choices.is_empty();
            for value in choices {
                let mut next = moves.clone();
                let row = &mut next[at];
                row.set_entry_choice(value);
                if let (Some(kind), EntryChoiceValue::CreatureType(typ)) =
                    (row.before.card.chosen_entry_counters(), value)
                {
                    let n = self
                        .resources
                        .iter()
                        .filter(|r| {
                            r.object.zone == Zone::Battlefield
                                && r.object.controller == row.controller
                                && CharacteristicWorld::kinds(self, r.id) & 1 != 0
                                && self.subtypes(r.id).has(r.object.card, typ.name())
                        })
                        .count() as u64;
                    row.counters.add(kind, n)
                }
                if self.visit_entry_values(next, at, actual, emit) {
                    return true;
                }
            }
            if !skip_unavailable {
                return false;
            }
        }
        if m.life_paid.is_none()
            && let EntryTapped::PayLife(cost) = m.intrinsic_entry_tapped()
        {
            for pay in [false, true] {
                if pay && self.life(m.controller) < i128::from(cost) {
                    continue;
                }
                let mut next = moves.clone();
                next[at].life_paid = Some(pay);
                next[at].tapped |= !pay;
                if self.visit_life_payment(
                    m.controller,
                    if pay { i128::from(cost) } else { 0 },
                    &moves,
                    &mut |w| w.visit_entry_values(next.clone(), at, actual, emit),
                ) {
                    return true;
                }
            }
            return false;
        }
        if m.needs_aura_attachment() {
            let mut any = false;
            if m.returned_aura.is_none() && m.before.card.enchants_player() {
                for player in [Player::P0, Player::P1] {
                    if ability_world::player_aura_can_enchant(
                        self,
                        m.before.card,
                        m.before.name,
                        m.controller,
                        player,
                    ) {
                        any = true;
                        let mut next = moves.clone();
                        next[at].player_attachment = Some(player);
                        if self.visit_entry_values(next, at + 1, actual, emit) {
                            return true;
                        }
                    }
                }
            } else {
                let preview =
                    std::cell::LazyCell::new(|| self.preview_entry_view(&m.replacement_preview()));
                for r in &self.resources {
                    let target = self.reference(r.id);
                    if m.can_enter_attached_to(self, target, || preview.as_ref()) {
                        any = true;
                        let mut next = moves.clone();
                        next[at].attachment = Some(target);
                        if self.visit_entry_values(next, at + 1, actual, emit) {
                            return true;
                        }
                    }
                }
            }
            if !any {
                let mut next = moves.clone();
                next[at].reject_aura_entry();
                return self.visit_entry_values(next, at + 1, actual, emit);
            }
            return false;
        }
        self.visit_entry_values(moves, at + 1, actual, emit)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    fn visit_entry_riot(
        &self,
        mut moves: Vec<entries::EntryMove>,
        from: usize,
        grant_possible: bool,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        for index in from..moves.len() {
            let movement = &mut moves[index];
            if movement.skipped || movement.destination != Zone::Battlefield {
                continue;
            }
            let offer = movement.riot.or_else(|| {
                riot::potential(movement, grant_possible)
                    .then(|| self.preview_entry_riot(movement))
                    .flatten()
            });
            let Some(offer) = offer.filter(|offer| offer.remaining != 0) else {
                continue;
            };
            movement.riot = Some(offer);
            if !offer.can_add_counter {
                movement.apply_riot(0, offer.remaining);
                continue;
            }
            // The order of identical Riot choices changes neither the final
            // counter quantity nor whether the exact entrant gains haste.
            return (0..=offer.remaining).any(|counters| {
                let mut next = moves.clone();
                next[index].apply_riot(counters, offer.remaining - counters);
                self.visit_entry_riot(next, index + 1, grant_possible, actual, emit)
            });
        }
        self.visit_entry_counter_rows(moves, actual, emit)
    }

    fn visit_entry_counter_rows(
        &self,
        mut moves: Vec<entries::EntryMove>,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if actual.is_none_or(|b| !b.entry_bonuses_ready) {
            entries::apply_player_entry_counter_grants(self, &mut moves, |m| {
                self.preview_entry_view(m)
            });
            for &id in self.static_sources() {
                let provider = self.object(id);
                if provider.zone != Zone::Battlefield {
                    continue;
                }
                for group in provider.card.static_ability_groups() {
                    for fragment in group.fragments {
                        if matches!(
                            fragment,
                            StaticAbilityFragment::ControlledAdventureCreatureEntryCounter
                                | StaticAbilityFragment::OtherControlledNonHumanEntryCounter
                        ) && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            entries::add_filtered_creature_entry_counter(
                                &mut moves,
                                self.reference(id),
                                provider.controller,
                                fragment,
                                |m| self.preview_entry_view(m),
                            );
                        }
                        if let StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(kind) =
                            *fragment
                            && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            entries::add_legendary_creature_entry_counter(
                                &mut moves,
                                provider.controller,
                                kind,
                                |m| self.preview_entry_view(m),
                            );
                        }
                        if let crate::cards::StaticAbilityFragment::OtherControlledEntryCountersByManaValue {
                            filter, kind, maximum, at_most, above,
                        } = *fragment
                            && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            for movement in &mut moves {
                                if movement.destination == Zone::Battlefield
                                    && !movement.skipped
                                    && movement.controller == provider.controller
                                    && movement.before.reference != self.reference(id)
                                    && let Some(amount) = self.entry_counter_bonus_by_mana_value(movement, filter, maximum, at_most, above)
                                {
                                    movement.counters.add(kind, amount);
                                }
                            }
                        }
                        if matches!(fragment, StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana)
                            && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            entries::add_treasure_mana_entry_counters(&mut moves, self.reference(id), provider.controller,
                                |movement| self.preview_entry_view(movement));
                        }
                        if let StaticAbilityFragment::OtherControlledCreatureEntryCountersByStat {
                            kind,
                            amount,
                        } = *fragment
                            && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            let reference = self.reference(id);
                            let count = self.game.stat_value_in_world(
                                self,
                                amount,
                                reference,
                                provider.controller,
                            );
                            if count > 0 {
                                let count = u64::try_from(count)
                                    .capacity("projected entry counter bonus exhausted");
                                for movement in &mut moves {
                                    if movement.before.reference != reference
                                        && self
                                            .preview_entry_view(&movement.replacement_preview())
                                            .is_some_and(|view| {
                                                view.controller == provider.controller
                                                    && view.is_creature()
                                            })
                                    {
                                        movement.counters.add(kind, count);
                                    }
                                }
                            }
                        }
                        if matches!(
                            fragment,
                            StaticAbilityFragment::ControlledCreatureEntryCountersForLandsEntered
                        ) {
                            let count = self.entry_projection.as_ref().map_or_else(
                                || {
                                    self.game.state.players[provider.controller.index()]
                                        .lands_entered_this_turn
                                },
                                |projection| projection.lands_entered[provider.controller.index()],
                            );
                            if count > 0
                                && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                            {
                                for movement in &mut moves {
                                    if self
                                        .preview_entry_view(&movement.replacement_preview())
                                        .is_some_and(|view| {
                                            view.controller == provider.controller
                                                && view.is_creature()
                                        })
                                    {
                                        movement.counters.add(CounterKind::PlusOne, count);
                                    }
                                }
                            }
                        }
                        if let Some((subtype, kind, amount, other)) = fragment
                            .controlled_subtype_entry_counters(|| {
                                self.lost_life(provider.controller.other())
                            })
                            && self.fragment_available(id, |f| std::ptr::eq(f, fragment))
                        {
                            for movement in &mut moves {
                                if !movement.skipped
                                    && movement.destination == Zone::Battlefield
                                    && movement.controller == provider.controller
                                    && (!other || movement.before.reference != self.reference(id))
                                    && self.entry_replacement_has_subtype(movement, subtype)
                                {
                                    movement.counters.add(kind, amount);
                                }
                            }
                        }
                        let crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(subtype) =
                            fragment
                        else {
                            continue;
                        };
                        if !self.fragment_available(id,|f|matches!(f,crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(s)if s==subtype)){continue}
                        let count = self
                            .resources
                            .iter()
                            .filter(|r| {
                                r.object.zone == Zone::Battlefield
                                    && r.object.controller == provider.controller
                                    && self.subtypes(r.id).has(r.object.card, subtype)
                            })
                            .count() as u64;
                        for m in &mut moves {
                            if !m.skipped
                                && m.destination == Zone::Battlefield
                                && m.controller == provider.controller
                                && m.before.reference != self.reference(id)
                                && self.entry_replacement_has_subtype(m, subtype)
                            {
                                m.counters.add(CounterKind::PlusOne, count)
                            }
                        }
                    }
                }
            }
        }
        let mut order = (0..moves.len()).collect::<Vec<_>>();
        order.sort_by_key(|&i| (moves[i].controller != self.active, i));
        self.visit_entry_counters(moves, &order, 0, actual, emit)
    }
    fn visit_entry_counters(
        &self,
        moves: Vec<entries::EntryMove>,
        order: &[usize],
        at: usize,
        actual: Option<&entries::EntryBatch>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let Some(&index) = order.get(at) else {
            return self.visit_entry_timestamps(
                moves,
                actual.map_or_else(Vec::new, |b| b.timestamp_order.clone()),
                emit,
            );
        };
        let m = &moves[index];
        let current = self
            .entry_projection
            .as_ref()
            .and_then(|p| p.counter.as_ref())
            .filter(|p| p.index == index);
        let processed = actual.is_some_and(|b| b.counter_order[..b.counter_next].contains(&index))
            && current.is_none();
        if m.skipped || m.destination != Zone::Battlefield || m.counters.is_empty() || processed {
            return self.visit_entry_counters(moves, order, at + 1, actual, emit);
        }
        let type_sensitive =
            m.requires_characteristic_preview(self) || replacements::entry_kind_sensitive(self);
        let preview = if current.is_none()
            && (type_sensitive
                || replacements::entry_power_sensitive(self, m.controller, m.before.card))
        {
            self.preview_entry_view(&m.replacement_preview())
        } else {
            None
        };
        let (placement, mut used) = current.map_or_else(
            || {
                (
                    replacements::CounterPlacement {
                        placed_by: m.controller,
                        object: m.before.reference,
                        card: m.before.card,
                        owner: m.before.owner,
                        controller: m.controller,
                        protector: m.battle_protector,
                        subtypes: if type_sensitive {
                            preview.as_ref().map_or_else(
                                || Game::entry_replacement_subtypes(m),
                                |view| view.granted_subtypes,
                            )
                        } else {
                            Game::entry_replacement_subtypes(m)
                        },
                        kind: if type_sensitive {
                            preview
                                .as_ref()
                                .map_or_else(|| m.entry_kinds(), |view| view.kinds)
                        } else {
                            m.entry_kinds()
                        },
                        power: preview.as_ref().map_or(m.before.power, |view| view.power),
                        amount: m.counters.clone(),
                        effect: true,
                        entry_index: Some(index),
                        phyrexian_life: m.intrinsic_entry_phyrexian_life(),
                        private: false,
                    },
                    Vec::new(),
                )
            },
            |p| (p.placement.clone(), p.used.clone()),
        );
        let refresh = |placement: &replacements::CounterPlacement| {
            let mut refreshed = placement.clone();
            if m.requires_characteristic_preview(self)
                || replacements::entry_kind_sensitive(self)
                || replacements::entry_power_sensitive(self, m.controller, m.before.card)
            {
                let mut movement = m.clone();
                movement.counters = placement.amount.clone();
                if let Some(view) = self.preview_entry_view(&movement.replacement_preview()) {
                    refreshed.subtypes = view.granted_subtypes;
                    refreshed.kind = view.kinds;
                    refreshed.power = view.power;
                }
            }
            refreshed
        };
        replacements::counter_outcomes(self, &placement, &mut used, &refresh, &mut |amount| {
            let mut next = moves.clone();
            next[index].counters = amount.clone();
            self.visit_entry_counters(next, order, at + 1, actual, emit)
        })
    }
    fn visit_entry_timestamps(
        &self,
        moves: Vec<entries::EntryMove>,
        prefix: Vec<usize>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let mut rest = moves
            .iter()
            .enumerate()
            .filter(|(i, m)| {
                !prefix.contains(i)
                    && !m.skipped
                    && m.destination == Zone::Battlefield
                    && (Self::entry_has_timestamp(m)
                        || (moves.iter().any(|m| {
                            Game::hand_entry(m) && m.before.card.has_finite_hand_size_setting()
                        }) && Game::hand_entry(m)))
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        rest.sort_by_key(|&i| (moves[i].controller != self.active, i));
        let Some(&first) = rest.first() else {
            return self.commit_projected_entries(moves, &prefix, emit);
        };
        let controller = moves[first].controller;
        for index in rest
            .into_iter()
            .filter(|&i| moves[i].controller == controller)
        {
            let mut next = prefix.clone();
            next.push(index);
            if self.visit_entry_timestamps(moves.clone(), next, emit) {
                return true;
            }
        }
        false
    }
    fn entry_has_timestamp(m: &entries::EntryMove) -> bool {
        let card = m.before.card;
        m.copy_preparation
            .as_ref()
            .is_some_and(|copy| copy.recipe.is_some())
            || m.artifact_return
            || m.enchantment_return
            || m.animation.is_some()
            || m.ghost_vacuum_after.is_some()
            || m.food_return.is_some()
            || m.return_modification
                .is_some_and(|(kind, _)| kind != ReturnKind::WithoutAbilities)
            || CounterAmounts::from(&m.counters)
                .keyword_amounts()
                .iter()
                .any(|n| *n > 0)
            || card.base_stat_setter().is_some()
            || !card.live_static_effects().is_empty()
            || card.role().is_some()
            || card.has_layer6_provider()
    }
    pub(super) fn commit_projected_entries(
        &self,
        moves: Vec<entries::EntryMove>,
        order: &[usize],
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let mut next = self.clone();
        next.prepare_entry_projection();
        if next.day_night.is_none()
            && moves
                .iter()
                .any(|m| !m.skipped && m.destination == Zone::Battlefield && m.establishes_day)
        {
            next.day_night = Some(crate::cards::DayNight::Day);
        }
        for m in &moves {
            if !m.skipped {
                next.freeze_projected_entry_copy_model(m.before.id);
                next.remember_payment_departure(m.before.id);
            }
        }
        for m in &moves {
            if m.skipped {
                continue;
            }
            if m.before.zone == Zone::Battlefield && m.destination != Zone::Battlefield {
                next.permanent_left_battlefield[m.before.controller.index()] = true;
                next.zone_change_turn_history.record_battlefield_departure(
                    m.before.owner,
                    m.before.kinds,
                    m.destination,
                );
                next.void_active_this_turn |= m.before.kinds & 2 == 0;
                if m.destination == Zone::Graveyard && m.before.is_creature() {
                    next.zone_change_turn_history
                        .death_names
                        .record(m.before.name());
                    next.zone_change_turn_history
                        .controlled_non_skeleton_creature_died[m.before.controller.index()] |=
                        !m.before.has_subtype("Skeleton");
                }
                if next
                    .roles()
                    .and_then(|r| r.merged_permanent(m.before.reference))
                    .is_some()
                {
                    next.project_nonbattlefield_move(m.before.reference, m.destination, None);
                    continue;
                }
            }
            let mut entering_meld = m.meld.as_deref().copied();
            if m.destination == Zone::Battlefield
                && let Some(entry) = &mut entering_meld
            {
                if next.reference(entry.companion.card) != entry.companion
                    || next.object(entry.companion.card).zone != Zone::Exile
                {
                    return false;
                }
                entry.companion = next.project_nonbattlefield_move(
                    entry.companion,
                    Zone::Outside,
                    Some(entry.front_cards[1]),
                );
            }
            let face_down_physical = next.projected_face_down_physical(m.before.reference);
            let physical_copy = next
                .temporary_copy_rows_state()
                .as_ref()
                .and_then(|rows| rows.iter().find(|row| row.object == m.before.reference))
                .map(|row| (row.physical_card, row.physical_kind));
            let physical_card =
                physical_copy.map_or(next.object(m.before.id).card, |value| value.0);
            let row = next
                .resources
                .iter_mut()
                .find(|r| r.id == m.before.id)
                .expect("entry resource retained");
            let o = &mut row.object;
            if let Some((card, kind)) = physical_copy {
                o.card = card;
                o.copy_kind = kind;
            }
            o.resolve_spell_copy(m.before.zone, m.destination);
            o.card = if m.destination == Zone::Battlefield && m.face_down.is_some() {
                m.before.card
            } else if let Some(physical) = face_down_physical
                && m.before.zone == Zone::Battlefield
                && m.destination != Zone::Battlefield
            {
                physical.front_face()
            } else if m.destination == Zone::Battlefield
                && (m.source_before.is_some() || m.before.zone == Zone::Stack)
            {
                m.before.card
            } else if !o.is_token() && !o.is_spell_copy() {
                o.card.front_face()
            } else {
                o.card
            };
            o.zone = m.destination;
            o.generation = o
                .generation
                .checked_add(1)
                .capacity("virtual generation exhausted");
            o.controller = if m.destination == Zone::Battlefield {
                m.controller
            } else {
                o.owner
            };
            o.summoning_sick = m.destination == Zone::Battlefield;
            o.flashback = false;
            o.entered_from_cast_spell =
                m.destination == Zone::Battlefield && m.cast_origin.is_some();
            o.cast_marker = m.cast_marker();
            o.gained_keywords = Keywords::NONE;
            o.growth = Stats::default();
            o.counters = m.counters.hot();
            o.used_abilities = 0;
            o.loyalty_usage = LoyaltyUsage::UNUSED;
            o.class_level = 1;
            o.damage = 0;
            o.damaged_this_turn = false;
            o.dealt_damage_this_turn = false;
            o.targeted_this_turn_by = 0;
            o.dealt_damage_this_incarnation = false;
            o.dealt_combat_damage_this_incarnation = false;
            o.deathtouch_since_sba = false;
            o.attached_to = m.attachment;
            o.attached_to_player = m.player_attachment;
            o.tapped = m.tapped;
            row.attacking = false;
            let source = ObjectRef {
                card: row.id,
                generation: o.generation,
            };
            let projection = next.entry_projection.as_mut().unwrap();
            if m.uses_next_enchantment_creature_counters && m.destination == Zone::Battlefield {
                projection.roles.next_enchantment_creature_entry_counters[m.controller.index()] = 0;
            }
            if m.destination == Zone::Battlefield
                && let Some(entry) = entering_meld
            {
                projection
                    .roles
                    .melded_permanents
                    .push(meld::MeldedPermanent {
                        object: source,
                        entry,
                    });
            }
            if m.before.zone == Zone::Stack {
                projection.roles.continue_stack_characteristics(
                    m.source_before.as_deref().unwrap_or(&m.before),
                    source,
                    m.destination,
                );
            }
            let manifested = &mut projection.manifested;
            manifested.retain(|(object, _)| *object != m.before.reference);
            if m.destination == Zone::Battlefield
                && let Some(face_down) = m.face_down
            {
                manifested.push((source, face_down.physical));
            }
            live_counters::set(
                &mut next.named_counters,
                source,
                CounterAmounts::from(&m.counters)
                    .named
                    .cloned()
                    .map(Box::new),
            );
            if m.destination == Zone::Battlefield {
                next.entry_projection
                    .as_mut()
                    .unwrap()
                    .entered
                    .push(EntryTurnFact {
                        object: source,
                        controller: o.controller,
                        zombie: false,
                        equipment_or_spacecraft: false,
                        creature_types: Default::default(),
                    });
                if let Some(protector) = m.battle_protector {
                    next.entry_projection
                        .as_mut()
                        .unwrap()
                        .battle_protectors
                        .push((source, protector));
                }
                let p = next.entry_projection.as_mut().unwrap();
                if let Some(materials) = m.craft_materials.as_deref() {
                    p.craft_materials.push((source, materials.clone()));
                }
                if !p.static_sources.contains(&row.id) {
                    p.static_sources.push(row.id)
                }
                if o.card.is_attachment_source() && !p.attachment_sources.contains(&row.id) {
                    p.attachment_sources.push(row.id)
                }
            }
            if m.before.zone == Zone::Stack && !m.cast_added_creature_types.is_empty() {
                subtypes::continue_cast_type_effects(
                    &mut next.entry_projection.as_mut().unwrap().roles,
                    m.before.reference,
                    source,
                    m.destination,
                );
            }
            next.project_copy_departure(m.before.reference, source, m.before.zone, None);
            if m.destination == Zone::Battlefield
                && let Some(copy) = &m.copy_preparation
                && let Some(recipe) = copy
                    .recipe
                    .or_else(|| copy.masked_recipe.as_deref().copied())
            {
                let physical_card = m
                    .face_down
                    .map(|face| face.cause.definition())
                    .or(copy
                        .entering_face
                        .filter(|face| face.front_face() == physical_card.front_face()))
                    .unwrap_or(physical_card);
                next.install_projected_entry_copy(source, physical_card, recipe);
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(value) = m
                    .choice
                    .filter(|value| *value != EntryChoiceValue::Declined)
            {
                let source = next.reference(m.before.id);
                let origin = next.ability_origin(source.card);
                next.entry_projection.as_mut().unwrap().entry_values.push(
                    entry_choices::ChoiceRow {
                        object: source,
                        value,
                        origin,
                    },
                );
            }
        }
        for &i in order {
            let m = &moves[i];
            if m.skipped || m.destination != Zone::Battlefield {
                continue;
            }
            let source = next.reference(m.before.id);
            let p = next.entry_projection.as_mut().unwrap();
            if !Self::entry_has_timestamp(m) {
                continue;
            }
            let entry_copy = m
                .copy_preparation
                .as_ref()
                .is_some_and(|copy| copy.recipe.is_some());
            if entry_copy {
                p.roles.next_timestamp();
            }
            let timestamp = p.register(source, m.before.card);
            if entry_copy
                && let Some(rows) = p.temporary_copies.as_mut()
                && let Some(row) = rows.iter_mut().find(|row| row.object == source)
            {
                row.original_provider_time = Some(timestamp - 1);
                row.layers.last_mut().unwrap().value.provider_timestamp = timestamp;
            }
            keyword_counters::sync_effects(
                &mut p.roles,
                source,
                [0; CounterKind::KEYWORDS.len()],
                CounterAmounts::from(&m.counters).keyword_amounts(),
                Some(timestamp),
            );
            if let Some(animation) = m.animation {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::animation_view(
                        source,
                        timestamp,
                        *animation,
                        characteristic_layers::AnimationTypeMode::AddCreature,
                        None,
                        self.game.state.turn,
                    ));
            }
            if m.artifact_return {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::artifact_noncreature_form(
                        source, timestamp,
                    ));
            }
            if m.enchantment_return {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::enchantment_noncreature_form(
                        source, timestamp,
                    ));
                if let Some((definition, spec)) = m.returned_aura {
                    returned_auras::install(
                        &mut p.roles,
                        &mut p.attachment_sources,
                        source,
                        timestamp,
                        definition,
                        spec,
                    );
                }
            }
            if m.food_return.is_some() {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::food_form(source, timestamp));
            }
            if m.return_modification
                .is_some_and(|(kind, _)| kind == ReturnKind::FlyingRobot)
            {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::flying_robot_form(source, timestamp));
            }
            if let Some((kind, origin)) = m.return_modification
                && let Some((types, keywords)) = return_links::modification(kind)
            {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .creature_types
                    .push(subtypes::CreatureTypesEffectView {
                        recipient: source,
                        source: origin,
                        types,
                        additional: true,
                        until_cleanup: false,
                        timestamp,
                    });
                if keywords != Keywords::NONE {
                    p.roles.keyword_effects.push(KeywordEffectView {
                        recipient: source,
                        origin: KeywordEffectOrigin::Resolution { source: origin },
                        keywords,
                        rules: Keywords::NONE,
                        timestamp,
                        expires_turn: None,
                    });
                }
            }
            if let Some(recipient) = m.attachment
                && m.before.card.role().is_some()
            {
                p.roles.attached.push(RoleTimestampView {
                    aura: source,
                    recipient,
                    timestamp,
                });
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && m.copy_preparation
                    .as_ref()
                    .is_some_and(|copy| copy.recipe.is_some())
            {
                let source = next.reference(m.before.id);
                let active = copy_grant_origins::program_grant_active(&next, source);
                let p = next.entry_projection.as_mut().unwrap();
                let origin = active.then(|| p.roles.next_timestamp());
                p.provided_origins.retain(|(object, _)| *object != source);
                p.provided_origins.push((source, origin));
            }
        }
        // CR611.2e: surrounding characteristic effects exist as entrants enter,
        // after entrant static sources have received their timestamps.
        let ghost_timestamp = moves
            .iter()
            .any(|m| {
                !m.skipped && m.destination == Zone::Battlefield && m.ghost_vacuum_after.is_some()
            })
            .then(|| {
                next.entry_projection
                    .as_mut()
                    .unwrap()
                    .roles
                    .next_timestamp()
            });
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(origin) = m.ghost_vacuum_after
            {
                let recipient = next.reference(m.before.id);
                let p = next.entry_projection.as_mut().unwrap();
                let timestamp = ghost_timestamp.expect("ghost entries have a timestamp");
                p.roles
                    .creature_types
                    .push(subtypes::CreatureTypesEffectView {
                        recipient,
                        source: origin,
                        types: &["Spirit"],
                        additional: true,
                        until_cleanup: false,
                        timestamp,
                    });
                p.roles.base_stats.push(base_stats::BaseStatsEffectView {
                    recipient,
                    source: origin,
                    power: Some(1),
                    toughness: Some(1),
                    timestamp,
                    static_source: false,
                    permanent: true,
                    expires_at_next_turn_of: None,
                });
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(source) = m.as_entry_treasure_source()
            {
                let recipient = next.reference(m.before.id);
                next.entry_projection
                    .as_mut()
                    .unwrap()
                    .roles
                    .grant_returned_treasure(recipient, source, m.controller);
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(source) = m.as_entry_skeleton_source()
            {
                let recipient = next.reference(m.before.id);
                let p = next.entry_projection.as_mut().unwrap();
                return_links::apply_skeleton_return(&mut p.roles, recipient, source);
            }
        }
        for m in &moves {
            if !m.skipped && m.destination == Zone::Battlefield && m.has_riot_haste() {
                let recipient = next.reference(m.before.id);
                next.entry_projection
                    .as_mut()
                    .unwrap()
                    .roles
                    .grant_riot_haste(recipient);
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some((origin, keywords)) = m.keywords_after
            {
                let recipient = next.reference(m.before.id);
                let turn = next.game.state.turn;
                let p = next.entry_projection.as_mut().unwrap();
                let timestamp = p.roles.next_timestamp();
                p.roles.keyword_effects.push(KeywordEffectView {
                    recipient,
                    origin: KeywordEffectOrigin::Resolution { source: origin },
                    keywords: keywords.without(keywords.resolution_rules()),
                    rules: keywords.resolution_rules(),
                    timestamp,
                    expires_turn: if m.keywords_after_permanent {
                        None
                    } else {
                        Some(turn)
                    },
                });
                let row = next
                    .resources
                    .iter_mut()
                    .find(|r| r.id == recipient.card)
                    .unwrap();
                row.object.gained_keywords = row.object.gained_keywords.union(keywords);
            }
        }
        for m in &moves {
            if !m.skipped {
                next.entry_projection
                    .as_mut()
                    .unwrap()
                    .hand_size
                    .forget(m.before.reference);
            }
        }
        for i in Game::hand_entry_order_for(&moves, order, next.active) {
            let m = &moves[i];
            let source = next.reference(m.before.id);
            next.entry_projection
                .as_mut()
                .unwrap()
                .hand_size
                .register(source, m.before.card);
        }
        for m in &moves {
            if m.skipped || m.destination != Zone::Battlefield || !m.before.card.controls_attached()
            {
                continue;
            }
            if let Some(target) = m.attachment {
                let controller = next.object(target.card).controller;
                let p = next.entry_projection.as_mut().unwrap();
                if !p.controls.bases.iter().any(|r| r.object == target) {
                    p.controls.bases.push(continuous_control::ControlBase {
                        object: target,
                        controller,
                    });
                }
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some((ReturnKind::WithoutAbilities, source)) = m.return_modification
            {
                let recipient = next.reference(m.before.id);
                let p = next.entry_projection.as_mut().unwrap();
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .resolved_ability_modifications
                    .push(ResolvedAbilityModificationView {
                        recipient,
                        source,
                        keywords: Keywords::NONE,
                        timestamp,
                    });
            }
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(source) = m.blank_with_haste_after
            {
                let recipient = next.reference(m.before.id);
                let p = next.entry_projection.as_mut().unwrap();
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .resolved_ability_modifications
                    .push(ResolvedAbilityModificationView {
                        recipient,
                        source,
                        keywords: Keywords::HASTE,
                        timestamp,
                    });
            }
        }
        next.entry_projection.as_mut().unwrap().counter = None;
        next.refresh_control_projection();
        next.prune_source_linked_projection();
        next.refresh_enduring_projection();
        for m in &moves {
            if m.skipped || m.destination != Zone::Battlefield {
                continue;
            }
            let Some(attachment) = m.equipment_attachment() else {
                continue;
            };
            let recipient = attachment.recipient();
            let source = next.reference(m.before.id);
            if !equipment::can_attach(&next, source, recipient) {
                continue;
            }
            let reconfigure = equipment::has_reconfigure(&next, source.card);
            next.resources
                .iter_mut()
                .find(|r| r.id == source.card)
                .unwrap()
                .object
                .attached_to = Some(recipient);
            let p = next.entry_projection.as_mut().unwrap();
            let timestamp = p.roles.next_timestamp();
            if reconfigure {
                p.roles
                    .animations
                    .push(characteristic_layers::reconfigure_form(source, timestamp));
            }
            for row in &mut p.roles.live_static {
                if row.source == source {
                    row.timestamp = timestamp;
                }
            }
            for row in &mut p.roles.ability_timestamps {
                if row.source == source {
                    row.timestamp = timestamp;
                }
            }
            for row in &mut p.roles.base_stats {
                if row.static_source && row.source == source {
                    row.timestamp = timestamp;
                }
            }
            p.hand_size.assign(source);
        }
        next.refresh_control_projection();
        next.refresh_enduring_projection();
        for m in &moves {
            if m.skipped || m.destination != Zone::Battlefield {
                continue;
            }
            let source = next.reference(m.before.id);
            let kinds = CharacteristicWorld::kinds(&next, source.card);
            let controller = next.object(source.card).controller;
            let creature_types = if kinds & (1 | 128) != 0 {
                entry_history::EntryCreatureTypes::capture(
                    next.definition(source.card),
                    next.subtypes(source.card),
                )
                .0
            } else {
                Default::default()
            };
            let projection = next.entry_projection.as_mut().unwrap();
            // The final control layer may differ from the movement's initial controller.
            let entry = projection
                .entered
                .iter_mut()
                .rev()
                .find(|entry| entry.object == source)
                .expect("projected battlefield entry");
            entry.controller = controller;
            entry.creature_types = creature_types;
            if kinds & 16 != 0 {
                next.zone_change_turn_history
                    .record_artifact_entry(controller, 1);
            }
            if kinds & 2 != 0 {
                let count = &mut projection.lands_entered[controller.index()];
                *count = count
                    .checked_add(1)
                    .capacity("projected land entry history exhausted");
            }
            if !m.counters.has_any() {
                continue;
            }
            next.plus_one_counter_recipients[controller.index()] |= m.counters.plus_one > 0;
            let on_creature = kinds & 1 != 0;
            counter_placement_history::record(
                &mut next.counter_placement_history,
                source,
                m.controller,
                m.counters.plus_one > 0,
                m.counters.lore > 0,
                on_creature,
            );
        }
        next.visit_synced_bound_faces(&mut |world| {
            if moves
                .iter()
                .any(|movement| movement.post_entry_counters.is_some())
            {
                world.visit_post_entry_counter_events(&moves, 0, &mut Vec::new(), emit)
            } else {
                emit(world)
            }
        })
    }
    fn visit_post_entry_counter_events(
        &self,
        moves: &[entries::EntryMove],
        at: usize,
        changes: &mut Vec<(ObjectRef, Counters, Player)>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let Some(movement) = moves.get(at) else {
            if changes.is_empty() {
                return emit(self);
            }
            let mut next = self.clone();
            for (object, amount, player) in changes.iter() {
                let mut total = next.counter_amounts(object.card).to_owned();
                let before = CounterAmounts::from(&total).keyword_amounts();
                for kind in CounterKind::ALL {
                    total.add(kind, amount.get(kind));
                }
                let after = CounterAmounts::from(&total).keyword_amounts();
                next.resources
                    .iter_mut()
                    .find(|row| row.id == object.card)
                    .unwrap()
                    .object
                    .counters = total.hot();
                live_counters::set(&mut next.named_counters, *object, total.into_named());
                keyword_counters::sync_effects(
                    &mut next.entry_projection.as_mut().unwrap().roles,
                    *object,
                    before,
                    after,
                    None,
                );
                if amount.has_any() {
                    let controller = next.object(object.card).controller;
                    next.plus_one_counter_recipients[controller.index()] |= amount.plus_one > 0;
                    let on_creature = CharacteristicWorld::kinds(&next, object.card) & 1 != 0;
                    counter_placement_history::record(
                        &mut next.counter_placement_history,
                        *object,
                        *player,
                        amount.plus_one > 0,
                        amount.lore > 0,
                        on_creature,
                    );
                }
            }
            return emit(&next);
        };
        let Some((player, amounts)) = movement.post_entry_counters else {
            return self.visit_post_entry_counter_events(moves, at + 1, changes, emit);
        };
        if movement.skipped || movement.destination != Zone::Battlefield {
            return self.visit_post_entry_counter_events(moves, at + 1, changes, emit);
        }
        let object = self.reference(movement.before.id);
        let recipient = self.object(object.card);
        let mut amount = Counters::default();
        for &(kind, n) in amounts {
            amount.add(kind, n);
        }
        let placement = replacements::CounterPlacement {
            object,
            amount,
            placed_by: player,
            card: recipient.card,
            owner: recipient.owner,
            controller: recipient.controller,
            protector: self.battle_protector(object),
            subtypes: self.subtypes(object.card),
            kind: CharacteristicWorld::kinds(self, object.card),
            power: self.power(object.card),
            effect: true,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        // All replacement choices use the same completed entry world; earlier
        // recipients do not acquire their post-entry counters until all finish.
        replacements::counter_outcomes(
            self,
            &placement,
            &mut Vec::new(),
            &|p| p.clone(),
            &mut |amount| {
                changes.push((object, amount.clone(), player));
                let stop = self.visit_post_entry_counter_events(moves, at + 1, changes, emit);
                changes.pop();
                stop
            },
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(in crate::engine) fn cast_entry_action_fundable(&self, action: &Action) -> bool {
        // A completed legal mana ability must finish its mandatory entry choices
        // even when a foreign decision has already made its parent cast fail.
        if self.foreign_cast_choice_pending()
            && self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.capture.is_some())
        {
            return true;
        }
        if !matches!(
            action,
            Action::ChooseEntryCopy { .. }
                | Action::ChooseNextEntryCopy { .. }
                | Action::ChooseEntryExile { .. }
                | Action::FinishEntryExile
                | Action::ChooseEntryDevour { .. }
                | Action::FinishEntryDevour
                | Action::ChooseEntryRiot { .. }
                | Action::ChooseEntryBehold { .. }
                | Action::ChooseEntryValue { .. }
                | Action::ChooseEntryLife { .. }
                | Action::ChooseAuraAttachment { .. }
                | Action::ChooseAuraPlayerAttachment { .. }
                | Action::ChooseEntryReplacement { .. }
                | Action::ChooseEntryReplacementEntrant { .. }
                | Action::ChooseEntryTimestamp { .. }
                | Action::ChooseReplacement { .. }
                | Action::ChooseResolvedCounterReplacement { .. }
        ) {
            return true;
        }
        let caster = self
            .state
            .mana_announcement_stack
            .as_ref()
            .and_then(|v| v.first())
            .map(|f| f.announcement.item.controller)
            .or_else(|| self.state.announcing.as_ref().map(|a| a.item.controller));
        if self.semantic_actor() != caster {
            return true;
        }
        self.projected_cast_entries_fundable(Some(action))
    }
    /// Complete the current casting attempt after an entry decision, including
    /// outstanding entry choices and every suspended mana-payment ancestor.
    #[allow(
        dead_code,
        reason = "Consumed by the integrating foreign-entry rollback hook"
    )]
    pub(in crate::engine) fn current_cast_costs_fundable(&self) -> bool {
        self.projected_cast_entries_fundable(None)
    }
    fn projected_cast_entries_fundable(&self, action: Option<&Action>) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return true;
        };
        let transaction = a.cast_costs.as_ref().is_some_and(|c| c.mana_closed);
        let nested = self
            .state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.split_last())
            .filter(|_| a.production.is_some());
        let (mut world, goal) = if a.mana_output.is_some() {
            // The owned child has already paid. Its continuation is a frozen
            // parent declaration or a non-announcement resume, never its costs.
            (self.paid_mana_parent_world(a), None)
        } else if transaction {
            (self.cast_cost_world(a), None)
        } else if let Some((parent, outer)) = nested {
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
            (world, Some(goal))
        } else {
            let goal = self.funding_goal(a);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                a.item.kind == StackKind::Spell && convoke::item_potential(self, &a.item),
            );
            world.set_purpose(self.purpose_for_item(&a.item));
            world.set_payment_context(a);
            (world, Some(goal))
        };
        let mut complete = |w: &FundingState<'_>| {
            if a.mana_output.is_some() {
                w.visit_paid_mana_output(a, None, &mut |completed| {
                    completed.paid_mana_parent_fundable(a)
                })
            } else if let Some(goal) = &goal {
                w.visit_paid_mana_output(a, None, &mut |completed| {
                    completed.reachable(goal, &mut HashSet::new())
                })
            } else {
                w.cost_completion()
            }
        };
        let Some(mut batch) = self.state.entry_batch.as_deref().cloned() else {
            return complete(&world);
        };
        world.prepare_entry_projection();
        let counter_choice = match action {
            Some(Action::ChooseReplacement { source, ability }) => Some(
                replacements::CounterReplacementId::Printed(*source, *ability),
            ),
            Some(Action::ChooseResolvedCounterReplacement { effect }) => {
                Some(replacements::CounterReplacementId::Resolved(*effect))
            }
            _ => None,
        };
        world.entry_projection.as_mut().unwrap().counter =
            self.projected_entry_counter(counter_choice);
        match action {
            Some(Action::ChooseEntryExile { object }) => {
                let index = self.current_entry_exile_index().unwrap();
                batch.moves[index]
                    .exile_preparation
                    .get_or_insert_default()
                    .selected
                    .push(*object);
            }
            Some(Action::FinishEntryExile) => {
                let index = self.current_entry_exile_index().unwrap();
                batch.moves[index]
                    .exile_preparation
                    .get_or_insert_default()
                    .selection_closed = true;
            }
            Some(Action::ChooseEntryRiot { counter }) => {
                let index = batch.current_riot().unwrap();
                batch.moves[index].apply_riot(usize::from(*counter), usize::from(!*counter));
            }
            Some(Action::ChooseEntryDevour { object }) => {
                let index = self.current_entry_devour_index().unwrap();
                batch.moves[index]
                    .devour_preparation
                    .get_or_insert_default()
                    .selected
                    .push(*object);
            }
            Some(Action::FinishEntryDevour) => {
                let index = self.current_entry_devour_index().unwrap();
                let movement = &mut batch.moves[index];
                movement.entry_replacement_selected = false;
                movement.devour_preparation.get_or_insert_default().closed = true;
            }
            Some(Action::ChooseNextEntryCopy { effect }) => {
                let index = self
                    .current_entry_copy_index()
                    .expect("pending entry-copy choice");
                let Some(row) = next_entry_copies::rows(&world)
                    .iter()
                    .find(|r| r.effect == *effect)
                    .copied()
                else {
                    return false;
                };
                let recipe = row.blueprint(&world, |model| {
                    entry_copies::blueprint_in_world(&world, model.card)
                });
                next_entry_copies::apply(&mut batch.moves[index], row, recipe);
            }
            Some(Action::ChooseEntryCopy { object }) => {
                let index = self
                    .current_entry_copy_index()
                    .expect("pending entry-copy choice");
                if let Some(object) = object {
                    let movement = &mut batch.moves[index];
                    let choice = entry_copies::chosen_blueprint(
                        &world,
                        movement,
                        *object,
                        || entry_copies::blueprint_in_world(&world, object.card),
                        |m| world.preview_entry_view(m),
                    );
                    entry_copies::apply_choice(movement, *object, choice);
                } else {
                    batch.moves[index]
                        .copy_preparation
                        .get_or_insert_default()
                        .done = true;
                }
            }
            Some(Action::ChooseEntryValue { value }) => {
                let i = self
                    .current_entry_value_index()
                    .expect("active entry choice");
                let m = &mut batch.moves[i];
                m.set_entry_choice(*value);
                if batch.copying {
                    m.early_entry_choice = Some(entry_tap::EarlyEntryChoice::ValueFinished);
                }
                if let (Some(kind), EntryChoiceValue::CreatureType(typ)) =
                    (m.before.card.chosen_entry_counters(), *value)
                {
                    let count = world
                        .resources
                        .iter()
                        .filter(|r| {
                            r.object.zone == Zone::Battlefield
                                && r.object.controller == m.controller
                                && CharacteristicWorld::kinds(&world, r.id) & 1 != 0
                                && world.subtypes(r.id).has(r.object.card, typ.name())
                        })
                        .count() as u64;
                    m.counters.add(kind, count);
                }
            }
            Some(Action::ChooseAuraAttachment { object }) => {
                batch.moves[batch.choices[batch.next]].attachment = Some(*object)
            }
            Some(Action::ChooseAuraPlayerAttachment { player }) => {
                batch.moves[batch.choices[batch.next]].player_attachment = Some(*player)
            }
            Some(Action::ChooseEntryLife { pay }) => {
                let payment = batch
                    .tap_events
                    .get(batch.tap_next)
                    .and_then(|e| e.payment.map(|cost| (e.index, cost)));
                let (index, cost) = payment.unwrap_or_else(|| {
                    let i = batch.choices[batch.next];
                    let EntryTapped::PayLife(cost) = batch.moves[i].before.card.entry_tapped()
                    else {
                        unreachable!()
                    };
                    (i, cost)
                });
                let entering = batch.moves.clone();
                let m = &mut batch.moves[index];
                m.life_paid = Some(*pay);
                m.tapped |= !*pay;
                let payer = m.controller;
                if batch.copying {
                    m.early_entry_choice = Some(entry_tap::EarlyEntryChoice::Finished(*pay));
                }
                if payment.is_some() {
                    batch.tap_events[batch.tap_next].payment = None;
                }
                if *pay {
                    return world.visit_life_payment(
                        payer,
                        i128::from(cost),
                        &entering,
                        &mut |w| {
                            w.visit_entry_moves(
                                batch.moves.clone(),
                                false,
                                Some(&batch),
                                &mut complete,
                            )
                        },
                    );
                }
            }
            Some(Action::ChooseEntryBehold { object }) => {
                let event = &mut batch.tap_events[batch.tap_next];
                let Some(rule) = event.reveal.take() else {
                    return false;
                };
                let (options, already_controls) =
                    rule.options(&world, &batch.moves[event.index], &batch.moves);
                if object.is_some_and(|object| !options.contains(&object)) {
                    return false;
                }
                let satisfied = object.is_some() || already_controls;
                let movement = &mut batch.moves[event.index];
                if batch.copying {
                    movement.early_entry_choice =
                        Some(entry_tap::EarlyEntryChoice::Finished(satisfied));
                } else {
                    rule.apply(movement, satisfied);
                }
            }
            Some(Action::ChooseEntryReplacementEntrant { object }) => {
                let Some(movement) = batch
                    .moves
                    .iter_mut()
                    .find(|m| m.before.reference == *object)
                else {
                    return false;
                };
                movement.entry_replacement_selected = true;
            }
            Some(Action::ChooseEntryReplacement { source, intrinsic }) if batch.copying => {
                let Some((index, order)) = self.current_entry_replacement_order() else {
                    return false;
                };
                if !order
                    .effects
                    .iter()
                    .any(|effect| effect.source == *source && effect.intrinsic == *intrinsic)
                {
                    return false;
                }
                let movement = &mut batch.moves[index];
                if !*intrinsic {
                    world.exile_projected_entry(movement);
                } else if order.effects[0].kind == entry_devour::EntryReplacementEffectKind::Devour
                {
                    movement.devour_preparation.get_or_insert_default();
                } else {
                    movement.early_entry_choice = Some(entry_tap::EarlyEntryChoice::Selected);
                }
            }
            Some(Action::ChooseEntryReplacement { source, intrinsic }) => {
                let event = &mut batch.tap_events[batch.tap_next];
                let Some(i) = event
                    .effects
                    .iter()
                    .position(|e| e.source == *source && e.intrinsic == *intrinsic)
                else {
                    return false;
                };
                let effect = event.effects.remove(i);
                match effect.kind {
                    entry_tap::EntryTapKind::Tapped => batch.moves[event.index].tapped = true,
                    entry_tap::EntryTapKind::Untapped => batch.moves[event.index].tapped = false,
                    entry_tap::EntryTapKind::PayLife(cost) => event.payment = Some(cost),
                    entry_tap::EntryTapKind::Behold(s) => {
                        event.reveal = Some(entry_tap::EntryReveal::Behold(s))
                    }
                    entry_tap::EntryTapKind::RevealOrControl(s) => {
                        event.reveal = Some(entry_tap::EntryReveal::RevealOrControl(s))
                    }
                    entry_tap::EntryTapKind::RevealEitherSubtype(a, b) => {
                        event.reveal = Some(entry_tap::EntryReveal::RevealEitherSubtype(a, b))
                    }
                }
            }
            Some(Action::ChooseEntryTimestamp { object }) => {
                let Some(i) = batch
                    .moves
                    .iter()
                    .position(|m| m.before.reference == *object)
                else {
                    return false;
                };
                batch.timestamp_order.push(i);
            }
            Some(
                Action::ChooseReplacement { .. } | Action::ChooseResolvedCounterReplacement { .. },
            ) => {
                if world.entry_projection.as_ref().unwrap().counter.is_none() {
                    return true;
                }
            }
            None => {}
            _ => return true,
        }
        world.visit_entry_moves(batch.moves.clone(), false, Some(&batch), &mut complete)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'g> FundingState<'g> {
    pub(super) fn visit_mana_source_counter_placement(
        &self,
        object: ObjectRef,
        placement: Option<(CounterKind, u64)>,
        effect: bool,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let Some((kind, amount)) = placement.filter(|(_, amount)| *amount != 0) else {
            return emit(self);
        };
        if self.reference(object.card) != object
            || (effect && self.object(object.card).zone != Zone::Battlefield)
            || replacements::counters_prohibited(self, object)
        {
            return effect && emit(self);
        }
        let recipient = self.object(object.card);
        let placement = replacements::CounterPlacement {
            object,
            amount: Counters::of(kind, amount),
            placed_by: self.actor,
            card: recipient.card,
            owner: recipient.owner,
            controller: recipient.controller,
            protector: self.battle_protector(object),
            subtypes: self.subtypes(object.card),
            kind: CharacteristicWorld::kinds(self, object.card),
            power: self.power(object.card),
            effect,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        replacements::counter_outcomes(
            self,
            &placement,
            &mut Vec::new(),
            &|placement| placement.clone(),
            &mut |placed| {
                let mut next = self.clone();
                next.prepare_entry_projection();
                let mut total = next.counter_amounts(object.card).to_owned();
                let before = CounterAmounts::from(&total).keyword_amounts();
                for kind in CounterKind::ALL {
                    total.add(kind, placed.get(kind));
                }
                let after = CounterAmounts::from(&total).keyword_amounts();
                next.resources
                    .iter_mut()
                    .find(|row| row.id == object.card)
                    .unwrap()
                    .object
                    .counters = total.hot();
                live_counters::set(&mut next.named_counters, object, total.into_named());
                keyword_counters::sync_effects(
                    &mut next.entry_projection.as_mut().unwrap().roles,
                    object,
                    before,
                    after,
                    None,
                );
                if placed.has_any() {
                    let controller = next.object(object.card).controller;
                    next.plus_one_counter_recipients[controller.index()] |= placed.plus_one > 0;
                    counter_placement_history::record(
                        &mut next.counter_placement_history,
                        object,
                        self.actor,
                        placed.plus_one > 0,
                        placed.lore > 0,
                        placement.kind & 1 != 0,
                    );
                }
                next.refresh_control_projection();
                next.refresh_enduring_projection();
                emit(&next)
            },
        )
    }
    pub(super) fn visit_applied(
        &self,
        step: &FundingMove,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        self.visit_applied_for(step, None, emit)
    }

    pub(super) fn visit_applied_for(
        &self,
        step: &FundingMove,
        goal: Option<&FundingGoal>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if step.deferred_cost().is_some() {
            return self.visit_deferred(step, goal, emit);
        }
        let definition = step.ability.map(|index| {
            let definition = step.frozen.as_deref().map_or_else(
                || {
                    step.self_grant.map_or_else(
                        || {
                            step.borrowed
                                .map_or(self.resources[step.resource].object.card, |a| a.definition)
                        },
                        |g| g.0,
                    )
                },
                |f| f.definition,
            );
            (definition, index)
        });
        let life_cost = definition.map_or(0, |(card, ability)| {
            i128::from(card.activation(ability).cost.life)
        }) + i128::from(step.mana_activation_life_increase);
        if life_cost > 0 && self.life_replacement_possible {
            return self.visit_life_payment(self.actor, life_cost, &[], &mut |paid| {
                self.visit_mana_after_life(step, goal, definition, Some(paid), emit)
            });
        }
        self.visit_mana_after_life(step, goal, definition, None, emit)
    }

    fn visit_mana_after_life(
        &self,
        step: &FundingMove,
        goal: Option<&FundingGoal>,
        definition: Option<(Card, u16)>,
        paid: Option<&Self>,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let source_counter_cost =
            definition.and_then(|(definition, index)| definition.activation_put_counter(index));
        let needs_sacrifice_value = step
            .output
            .as_ref()
            .is_some_and(|output| matches!(output.recipe, ManaProduction::SacrificeManaValue(_)));
        if needs_sacrifice_value && step.external.is_none() {
            return false;
        }
        let counter_followup = definition.and_then(|(definition, index)| {
            let followup = definition.activation(index).mana_followup()?;
            let source = step.output.as_ref().map_or_else(
                || self.reference(self.resources[step.resource].id),
                |output| output.instance.source,
            );
            let cost = definition.activation(index).cost;
            let last_known = (matches!(followup, ManaFollowup::DamageController(_))
                && (cost.sacrifice || cost.exile_self || step.external.is_some()))
            .then(|| {
                let view = characteristic_query::CharacteristicQuery::in_world(self)
                    .object_view(source.card);
                DamageSource {
                    facts: DamageFacts::from_view(&view),
                    object: source.card,
                    reference: source,
                    controller: view.controller,
                    keywords: view.keywords,
                }
            });
            Some((source, followup, last_known))
        });
        if source_counter_cost.is_none()
            && step.external.is_none()
            && self.cast_costs.is_none()
            && self.continuation.is_none()
            && self.entry_projection.is_none()
            // A simple sacrifice can restore daybound or nightbound. Its new face
            // must exist in the payment world before calculating mana output.
            && !self.mismatched_bound_source()
            // A linked copy may be hiding the bound provider altogether.
            // Follow the full departure path for that source so expiry runs
            // before face synchronization and the next production choice.
            && !self.temporary_copy_rows_state().as_ref().is_some_and(|rows| {
                let source = self.reference(self.resources[step.resource].id);
                rows.iter().any(|row| {
                    row.object != source
                        && row.layers.iter().any(|layer| layer.value.deadline.source() == Some(source))
                })
            })
            && self.game.state.exile_links.is_empty()
            && self.game.state.zone_rules.is_none()
            && self
                .active_melds()
                .all(|meld| meld.object.card != self.resources[step.resource].id)
            && self.active_merges().all(|merge| merge.object.card != self.resources[step.resource].id)
            && {
                #[cfg(feature = "test-support")]
                {
                    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|p| p.get().is_none())
                }
                #[cfg(not(feature = "test-support"))]
                {
                    true
                }
            }
            && self.game.state.death_exile_replacements.is_none()
            && !self.live_damage_exile(self.reference(self.resources[step.resource].id))
            && !self.game.state.players[self.actor.other().index()].exile_opposing_creature_deaths
            && self.counter_count(self.resources[step.resource].id, CounterKind::Finality) == 0
        {
            let mut next = self.clone();
            let (bonus, tap_source) = next.apply(step, false, paid);
            let receipt = bonus.with_event_effects(&next, self.actor, tap_source);
            if let Some(production) = next.singleton_output(step, &receipt)
                && let Some(replaced) = receipt.replace_production(production)
                && let Some(bonus) = receipt.singleton(production)
                && next.completed_mana_fits(replaced, bonus.total)
            {
                next.add_funding_output(step, &bonus, replaced);
                return next.visit_mana_followup(counter_followup, emit);
            }
            return next.visit_output(step, &receipt, counter_followup, goal, emit);
        }
        let external = if let Some(external) = &step.external {
            let source = &self.resources[step.resource];
            let card = step.frozen.as_ref().map_or_else(
                || step.self_grant.map_or(source.object.card, |g| g.0),
                |f| f.definition,
            );
            let ability = step
                .borrowed
                .map_or_else(|| card.activation(step.ability.unwrap()), |b| b.rules());
            let Some(spec) = ability
                .cost
                .additional
                .and_then(|printed| external.payment_spec(printed))
            else {
                return false;
            };
            let reference = step
                .output
                .as_ref()
                .map_or_else(|| self.reference(source.id), |o| o.instance.source);
            if external
                .selection
                .objects()
                .iter()
                .any(|&object| !self.cost_object(spec, object, reference))
            {
                return false;
            }
            Some((external, spec))
        } else {
            None
        };
        let source = &self.resources[step.resource];
        let reference = step
            .output
            .as_ref()
            .map_or_else(|| self.reference(source.id), |o| o.instance.source);
        let mut next = self.clone();
        // Keep the post-payment counter snapshot until replacement planning.
        // Paying away the final Finality counter must differ from sacrificing
        // a permanent which still has one after the counter cost.
        let (bonus, tap_source) = next.apply(step, true, paid);
        let departed = source.object.zone != next.object(source.id).zone;
        let destination = next.object(source.id).zone;
        if departed {
            next.resources[step.resource].object.zone = source.object.zone;
        }
        // The staged source remains present until a replacement plan commits.
        next.refresh_control_projection();
        next.prune_source_linked_projection();
        next.refresh_enduring_projection();
        // A returned card or an object spent by another cost cannot substitute
        // for an exact selected incarnation.
        if external.is_some_and(|(cost, _)| {
            cost.selection.objects().iter().any(|&object| {
                next.reference(object.card) != object
                    || next.object(object.card).zone != self.object(object.card).zone
                    || departed && object == reference
            })
        }) {
            return false;
        }
        // The executor taps before this source-counter event, then performs
        // departure costs. Retain the captured tap bonus while replacements
        // update the counter world used by subsequent costs and mana output.
        next.visit_mana_source_counter_placement(
            reference,
            source_counter_cost,
            false,
            &mut |world| {
                world.visit_mana_cost_departures(
                    reference,
                    departed.then_some(destination),
                    external,
                    needs_sacrifice_value,
                    &mut |world, sacrifice_value| {
                        let bound_step = sacrifice_value.map(|value| {
                            let mut bound = step.clone();
                            let output = bound.output.as_mut().expect("scaled mana output");
                            output.recipe = output.recipe.with_sacrifice_mana_value(value);
                            bound
                        });
                        let step = bound_step.as_ref().unwrap_or(step);
                        let bonus = bonus.with_event_effects(world, self.actor, tap_source);
                        world.visit_output(step, &bonus, counter_followup, goal, emit)
                    },
                )
            },
        )
    }
    pub(super) fn visit_mana_cost_departures(
        &self,
        source: ObjectRef,
        source_departure: Option<Zone>,
        external: Option<(&ExternalManaCost, AdditionalCost)>,
        needs_sacrifice_value: bool,
        emit: &mut dyn FnMut(&Self, Option<u64>) -> bool,
    ) -> bool {
        // Match pay_activation followed by pay_additional_cost. These are
        // ordered cost components; a source's departure can remove a replacement
        // or change control before the selected permanent's departure.
        let mut after_source = |world: &Self| {
            let Some((cost, spec)) = external else {
                return emit(world, None);
            };
            let objects = cost.selection.objects();
            if let Some(threshold) = evidence::threshold(spec) {
                return world.visit_evidence_mana_cost_groups(
                    spec,
                    source,
                    threshold,
                    objects,
                    cost.exact,
                    &mut |objects| {
                        world.cost_departures(objects, Zone::Exile, &mut |world| emit(world, None))
                    },
                );
            }
            if objects
                .iter()
                .any(|&object| !world.cost_object(spec, object, source))
            {
                return false;
            }
            match spec.kind.payment_kind() {
                EffectChoiceKind::TapPermanents(amount) if objects.len() == amount as usize => {
                    let mut next = world.clone();
                    for object in objects {
                        let Some(resource) = next
                            .resources
                            .iter_mut()
                            .find(|resource| resource.id == object.card)
                        else {
                            return false;
                        };
                        resource.object.tapped = true;
                    }
                    emit(&next, None)
                }
                EffectChoiceKind::Sacrifice => {
                    let value = if needs_sacrifice_value {
                        let [object] = objects else {
                            return false;
                        };
                        Some(CharacteristicWorld::mana_value(world, object.card))
                    } else {
                        None
                    };
                    world.cost_departures(objects, Zone::Graveyard, &mut |world| emit(world, value))
                }
                EffectChoiceKind::ExileGraveyard => {
                    world.cost_departures(objects, Zone::Exile, &mut |world| emit(world, None))
                }
                _ => false,
            }
        };
        if let Some(destination) = source_departure {
            self.cost_departures(&[source], destination, &mut after_source)
        } else if external.is_some() {
            after_source(self)
        } else {
            self.visit_linked_returns(&mut after_source)
        }
    }
    pub(super) fn continuation_memo_safe(&self) -> bool {
        // An initial copy profile is immutable for this query, just like its
        // Game's rule tables. Changed recipes and projected entries still need
        // the old complete-world search. Source-bound layers remain outside
        // early reuse, including hidden layers which could become active.
        self.entry_projection.is_none()
            && self.copy_recipes == self.game.state.copy_recipes
            && self
                .game
                .state
                .temporary_copies
                .as_ref()
                .is_none_or(|rows| {
                    rows.iter().all(|row| {
                        row.layers
                            .iter()
                            .all(|layer| layer.value.deadline.source().is_none())
                    })
                })
    }
    pub(super) fn scoped_continuation_query(&self) -> Option<Self> {
        if self.continuation_memo.is_some()
            || self.continuation.is_none()
            || !self.continuation_memo_safe()
        {
            return None;
        }
        let current = self.continuation.as_deref()?;
        let mut memo = ContinuationMemo::default();
        current.head.collect_funding_references(&mut memo.exact);
        for frame in current.outer {
            frame
                .announcement
                .collect_funding_references(&mut memo.exact);
        }
        if let Some(payment) = self
            .game
            .state
            .crew
            .as_ref()
            .and_then(|c| c.payment.as_deref())
        {
            memo.contributors = true;
            memo.exact.insert(payment.source.card);
            memo.exact.extend(payment.selected.iter().map(|r| r.card));
        }
        if let Some(payment) = self.game.state.saddle_payment.as_deref() {
            memo.contributors = true;
            memo.exact.insert(payment.source.card);
            memo.exact.extend(payment.selected.iter().map(|r| r.card));
        }
        memo.contributors |= self.contributors.is_some();
        // The profile itself is fixed, but copied recipients may otherwise
        // resemble an ordinary basic whose colors, types or power differ.
        if let Some(rows) = &self.copy_recipes {
            memo.exact.extend(rows.iter().map(|row| row.object.card));
        }
        if let Some(rows) = &self.game.state.temporary_copies {
            memo.exact.extend(rows.iter().map(|row| row.object.card));
        }
        if let Some(rows) = &self.game.state.self_granted_abilities {
            memo.exact.extend(rows.iter().map(|r| r.recipient.card));
        }
        if let Some(rows) = &self.game.state.borrowed_links {
            for row in rows.iter() {
                memo.exact.insert(row.source.card);
                memo.exact.insert(row.exiled.card);
            }
        }
        for row in &self.game.state.exile_links {
            memo.exact.insert(row.source.card);
            memo.exact.insert(row.exiled.card);
        }
        let mut query = self.clone();
        query.continuation_memo = Some(Rc::new(memo));
        Some(query)
    }
    pub(super) fn set_funding_continuation(
        &mut self,
        head: &'g Announcement,
        outer: &'g [mana_announcements::ManaAnnouncement],
        quality: Option<&'g mana_lots::Quality>,
    ) {
        // A caller installing a new immutable chain starts a separate query.
        // Only the explicit parent transition below restores its scoped cache.
        self.continuation_memo = None;
        // The child constructor retained its own costs and mana witnesses.
        // Every enclosing payment also needs its exact nonmana objects, even
        // when they have no mana ability or continuous-effect provider role.
        let mut retained = HashSet::new();
        head.collect_funding_references(&mut retained);
        for frame in outer {
            frame.announcement.collect_funding_references(&mut retained);
        }
        if let Some(payment) = self
            .game
            .state
            .crew
            .as_ref()
            .and_then(|crew| crew.payment.as_deref())
        {
            retained.insert(payment.source.card);
            retained.extend(payment.selected.iter().map(|object| object.card));
        }
        if let Some(payment) = self.game.state.saddle_payment.as_deref() {
            retained.insert(payment.source.card);
            retained.extend(payment.selected.iter().map(|object| object.card));
        }
        let mut missing = retained
            .into_iter()
            .filter(|id| !self.resources.iter().any(|resource| resource.id == *id))
            .collect::<Vec<_>>();
        missing.sort_unstable();
        for id in missing {
            // An already projected resource must never be replaced with its
            // Game snapshot. Absent objects still use the current world view;
            // exact incarnation checks remain the payment's responsibility.
            let object = self.object(id).clone();
            let attacking = self.attacking(id);
            self.resources.push(Resource {
                id,
                object,
                attacking,
            });
        }
        if !outer.is_empty() {
            // Each actual ancestor has already selected its cost before opening
            // a mana window. Count every frozen payment conservatively, even
            // though strict spell-only lots can only pay the final spell. If a
            // future route has an unlocked cost, retain exact lot amounts.
            let demand = std::iter::once(head)
                .chain(outer.iter().map(|frame| &frame.announcement))
                .try_fold(0u128, |total, announcement| {
                    announcement.total_cost.or(announcement.cost).map(|cost| {
                        total
                            + cost.colored.into_iter().map(u128::from).sum::<u128>()
                            + u128::from(cost.generic)
                    })
                });
            self.spell_lot_demand = self
                .spell_lot_demand
                .zip(demand)
                .map(|(previous, demand)| previous.max(demand));
        }
        self.active_mana_keys = Some(
            std::iter::once(head)
                .chain(outer.iter().map(|frame| &frame.announcement))
                .filter(|a| a.production.is_some())
                .filter_map(|a| a.item.mana_activation_key())
                .collect(),
        );
        let terminal = head
            .mana_output
            .as_ref()
            .and_then(|o| o.resume.as_deref())
            .is_some_and(|pending| self.game.guided_mana_goal(pending).is_some());
        self.continuation =
            (head.production.is_some() && (!outer.is_empty() || terminal)).then(|| {
                Box::new(PaymentContinuation {
                    head,
                    outer,
                    quality,
                })
            });
    }
    // Each pending activation has to leave the original spell payable.
    // Charge every locked output, but allow an unresolved color choice
    // to supply any missing symbol.
    pub(super) fn pending_filter_deficit(&self, proposed: Option<(&FundingGoal, Mana)>) -> bool {
        let Some(chain) = self.continuation.as_deref() else {
            return false;
        };
        let Some((first, parents)) = chain.outer.split_first() else {
            return false;
        };
        let spell = &first.announcement;
        if spell.item.kind != StackKind::Spell
            || spell.item.controller != self.actor
            || spell.cast_costs.is_some()
            || spell.additional_cost().is_some()
            || spell.convoke.is_some()
            || spell.tap_payment().is_some()
            || self.cast_costs.is_some()
            || self.has_contributions()
        {
            return false;
        }
        let filter = |goal: &FundingGoal| {
            let (source, slot, _, definition, None, ActivationCostRoute::Printed) =
                goal.source.as_ref()?
            else {
                return None;
            };
            let object = self.object(source.card);
            (goal.actor == self.actor
                && goal.requires_mana()
                && goal.reserve.is_none()
                && self.reference(source.card) == *source
                && object.zone == Zone::Battlefield
                && object.controller == self.actor
                && object.card == *definition
                // The total locked at announcement can be lower than the
                // printed cost even when its reducer has since left play.
                && if definition.activation(*slot).cost.tap {
                    !object.tapped
                } else {
                    goal.mana_total() >= 2
                }
                && self.unit_filter(source.card, *slot))
            .then_some((*source, *slot))
        };
        let mut committed = Vec::new();
        for a in std::iter::once(chain.head).chain(parents.iter().map(|p| &p.announcement)) {
            let Some(output) = a.production else {
                return false;
            };
            if !matches!(a.item.kind, StackKind::ActivatedAbility { .. })
                || a.item.self_granted_activation.is_some()
                || a.item.attachment_trigger.is_some()
                || a.tap_payment().is_some()
            {
                return false;
            }
            let Some((source, slot)) = filter(&self.game.funding_goal(a)) else {
                return false;
            };
            if output != [0; 6] {
                committed.push((source, slot, output));
            }
        }
        if let Some((goal, output)) = proposed {
            let Some((source, slot)) = filter(goal) else {
                return false;
            };
            if output != [0; 6] {
                committed.push((source, slot, output));
            }
        }
        // Retain the projected taps and mana pool, including mana already
        // spent on inner abilities. Only the payment context changes.
        let mut outer = self.clone();
        outer.continuation = None;
        outer.set_purpose(self.game.purpose_for_item(&spell.item));
        outer.set_payment_context(spell);
        let goal = self.game.funding_goal(spell);
        !outer.mana_inventory_can_change(&goal) && outer.fixed_taps_cannot_pay(&goal, &committed)
    }

    pub(super) fn complete_funding_continuation(&self, goal: &FundingGoal) -> bool {
        self.complete_funding_continuation_for(goal, None)
    }
    pub(super) fn complete_funding_continuation_for(
        &self,
        goal: &FundingGoal,
        forced_payment: Option<Mana>,
    ) -> bool {
        self.visit_funding_continuation_plans(goal, forced_payment, false, &mut |_| true)
    }
    pub(super) fn visit_funding_continuation_allocations(
        &self,
        goal: &FundingGoal,
        forced_payment: Option<Mana>,
        emit: &mut dyn FnMut(&[[u64; 6]]) -> bool,
    ) -> bool {
        self.visit_funding_continuation_plans(goal, forced_payment, true, emit)
    }
    fn visit_funding_continuation_plans(
        &self,
        goal: &FundingGoal,
        forced_payment: Option<Mana>,
        independent_plans: bool,
        emit: &mut dyn FnMut(&[[u64; 6]]) -> bool,
    ) -> bool {
        if !independent_plans && let Some(query) = self.scoped_continuation_query() {
            return query.visit_funding_continuation_plans(goal, forced_payment, false, emit);
        }
        let Some(current) = self.continuation.as_deref() else {
            return self.cost_completion() && emit(&[]);
        };
        let a = current.head;
        let Some(production) = a.production else {
            return self.cost_completion();
        };
        let parent = current.outer.split_last();
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return false;
        };
        let Some(resource) = self.resources.iter().position(|r| {
            r.id == a
                .item
                .source
                .expect("cost announcement has object source")
                .object
                .card
        }) else {
            return false;
        };
        let parent_goal = parent.map(|(parent, _)| self.game.funding_goal(&parent.announcement));
        let purpose = self.payment_purpose(goal);
        let adjusted = cast_origins::payment_goal(self, goal, purpose);
        let mut found = false;
        let pool = mana_lots::available(self.mana, &self.lots, purpose);
        // A concrete payment has already fixed every component. Constrain
        // the pool to that vector so the enumerator has at most one leaf,
        // even with billions of floating units of several colors.
        let pool = if let Some(forced) = forced_payment {
            if forced
                .iter()
                .zip(pool)
                .any(|(&paid, held)| u128::from(paid) > held)
                || forced.into_iter().map(u64::from).sum::<u64>()
                    != adjusted.required.into_iter().map(u64::from).sum::<u64>() + adjusted.generic
            {
                return false;
            }
            forced.map(u128::from)
        } else {
            pool
        };
        funding_payments(pool, adjusted.required, adjusted.generic, |payment| {
            if found {
                return;
            }
            let visit_allocation = |allocation: Vec<[u64; 6]>| {
                if found {
                    return;
                }
                use additional_costs::ManaCostObjects;
                let mut finish = |external| {
                    let step = FundingMove {
                        resource,
                        ability: Some(ability),
                        mana_activation_life_increase: a.item.mana_activation_life_increase,
                        grantor: a.item.attachment_trigger.as_ref().and_then(|grant| {
                            grant
                                .granting_card
                                .granted_mana_template(Some(ability))
                                .then_some(grant.grantor)
                        }),
                        borrowed: None,
                        self_grant: a.item.self_granted_activation.as_ref().map(|g| {
                            (
                                a.item.source.expect("self-granted source").card,
                                g.grant_timestamp,
                            )
                        }),
                        payment,
                        counters: a.counter_payment.clone(),
                        production,
                        quality: current.quality.copied(),
                        allocation: allocation.clone(),
                        external,
                        output: a.mana_output.clone(),
                        frozen: Some(Box::new(FrozenFundingActivation {
                            definition: a
                                .item
                                .source
                                .expect("cost announcement has object source")
                                .card,
                            borrowed_slot: a.item.borrowed_slot,
                            began_as_artifact: a.item.began_artifact_activation(),
                        })),
                    };
                    // A visited-world memo answers one existential question, not
                    // every physical plan. Distinct allocations may converge on the
                    // same successful suffix; retain that suffix independently for
                    // each plan while preserving pruning within its boolean query.
                    let query = independent_plans.then(|| {
                        let mut query = self.clone();
                        query.continuation_memo = None;
                        query.scoped_continuation_query().unwrap_or(query)
                    });
                    let query = query.as_ref().unwrap_or(self);
                    let viable = query.visit_applied(&step, &mut |w| {
                        let Some((parent, outer)) = parent else {
                            return a
                                .mana_output
                                .as_ref()
                                .and_then(|o| o.resume.as_deref())
                                .is_some_and(|pending| w.guided_mana_resume_fundable(pending));
                        };
                        let mut next = w.clone();
                        if a.additional_cost().is_some_and(|spec| {
                            matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                        }) {
                            // The child's exact tap was just paid. Its reservation
                            // cannot survive as a fresh unpaid parent cost. The
                            // parent's own selections are installed below.
                            next.cost_group = None;
                        }
                        next.set_funding_continuation(
                            &parent.announcement,
                            outer,
                            parent.quality.as_ref().map(|(_, q)| q),
                        );
                        next.continuation_memo = query.continuation_memo.clone();
                        next.set_purpose(self.game.purpose_for_item(&parent.announcement.item));
                        next.convoke = parent.announcement.item.kind == StackKind::Spell
                            && convoke::item_potential(self, &parent.announcement.item);
                        next.set_payment_context(&parent.announcement);
                        next.reachable_with_evidence(
                            parent_goal.as_ref().expect("parent goal"),
                            parent.announcement.evidence.as_ref().map(|e| e.threshold),
                            &mut HashSet::new(),
                        )
                    });
                    viable && emit(&step.allocation)
                };
                let spec = a.additional_cost().filter(|_| !a.additional_paid);
                if let Some(threshold) = spec.and_then(evidence::threshold) {
                    let (prefix, exact) =
                        a.evidence.as_ref().map_or((&[][..], false), |selection| {
                            (selection.selected.as_slice(), selection.complete)
                        });
                    found = finish(Some(ExternalManaCost::evidence(threshold, prefix, exact)));
                } else if spec.is_some_and(|spec| spec.kind == EffectChoiceKind::Forage) {
                    let source = a.item.source.unwrap();
                    let rules = source.card.activation(ability);
                    let (route, prefix) = a.forage.as_ref().map_or((None, &[][..]), |selection| {
                        (selection.route, selection.selected.as_slice())
                    });
                    found = self.visit_forage_mana_cost_groups(
                        source.object,
                        route,
                        prefix,
                        rules.cost.sacrifice || rules.cost.exile_self,
                        &mut |cost| finish(Some(cost)),
                    );
                } else if let Some(spec) = spec
                    && matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                {
                    let source = a.item.source.unwrap().object;
                    let rules = a.item.source.unwrap().card.activation(ability);
                    let prefix = a.additional_group.as_deref().map_or(&[][..], Vec::as_slice);
                    // The projected candidate prefix can extend a saved announcement.
                    let prefix = self
                        .cost_group
                        .as_ref()
                        .filter(|(cost, group)| *cost == spec && group.starts_with(prefix))
                        .map_or(prefix, |(_, group)| group.as_slice());
                    found = self.visit_tap_mana_cost_groups(
                        spec,
                        source,
                        prefix,
                        |object| {
                            (rules.cost.tap || rules.cost.sacrifice || rules.cost.exile_self)
                                && object == source
                        },
                        &mut |objects| {
                            finish(Some(ExternalManaCost {
                                selection: ManaCostObjects::from_slice(objects),
                                kind: spec.kind,
                                exact: true,
                            }))
                        },
                    );
                } else {
                    let external = spec
                        .zip(a.additional)
                        .map(|(spec, object)| ExternalManaCost {
                            selection: ManaCostObjects::One(object),
                            kind: spec.kind,
                            exact: true,
                        });
                    found = finish(external);
                }
            };
            mana_lots::visit_cost_allocations(
                self.game,
                self.mana,
                &self.lots,
                purpose,
                payment,
                payment_symbols::restricted(&self.lots).then(|| {
                    payment_symbols::Cost::adjusted(
                        goal.required,
                        adjusted,
                        goal.snow_cost(),
                        false,
                    )
                }),
                visit_allocation,
            );
        });
        found
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    fn install_projected_entry_copy(
        &mut self,
        object: ObjectRef,
        physical_card: Card,
        recipe: CopyRecipe,
    ) {
        let physical_kind = self.object(object.card).copy_kind;
        let original_recipe = self.stored_recipe(object.card);
        let origin = self
            .entry_projection
            .as_mut()
            .unwrap()
            .roles
            .next_acquisition();
        let row = temporary_copy::Row::as_entry(
            object,
            physical_card,
            physical_kind,
            original_recipe,
            recipe,
            origin,
        );
        if self.face_down(object.card) {
            self.entry_projection
                .as_mut()
                .unwrap()
                .temporary_copies
                .get_or_insert_default()
                .push(row);
            return;
        }
        let target = &mut self
            .resources
            .iter_mut()
            .find(|r| r.id == object.card)
            .unwrap()
            .object;
        let recipe = row
            .materialize_into(target, Some(row.active()), None)
            .expect("the chosen entry copy has an active layer");
        if let Some(rows) = self.copy_recipes.as_mut() {
            rows.retain(|row| row.object != object);
        }
        let recipes = self.copy_recipes.get_or_insert_default();
        let index = recipes.partition_point(|row| row.object.card < object.card);
        recipes.insert(index, copies::CopyRow { object, recipe });
        let p = self.entry_projection.as_mut().unwrap();
        p.copy_origins.retain(|(source, _)| *source != object);
        p.copy_origins.push((object, Some(origin)));
        p.copy_origins.sort_by_key(|(source, _)| *source);
        p.temporary_copies.get_or_insert_default().push(row);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    fn visit_entry_copy_choices(
        &self,
        moves: Vec<entries::EntryMove>,
        seen: &mut Vec<(usize, CopyRecipe, Option<Counters>)>,
        emit: &mut dyn FnMut(Vec<entries::EntryMove>) -> bool,
    ) -> bool {
        let Some(index) = next_entry_copies::current_index(self, &moves, self.active, |m| {
            self.preview_entry_view(m)
        }) else {
            return emit(moves);
        };
        let movement = &moves[index];
        for row in next_entry_copies::applicable(self, movement, |m| self.preview_entry_view(m)) {
            let mut branch = moves.clone();
            let recipe = row.blueprint(self, |model| {
                entry_copies::blueprint_in_world(self, model.card)
            });
            next_entry_copies::apply(&mut branch[index], *row, recipe);
            if self.visit_entry_copy_choices(branch, seen, emit) {
                return true;
            }
        }
        if !entry_copies::needs_copy(movement) {
            return false;
        }
        let spec = movement.before.card.entry_copy().unwrap();
        let mut ids = (0..self.game.state.objects.len())
            .map(|id| id as CardId)
            .collect::<Vec<_>>();
        ids.extend(self.resources.iter().map(|resource| resource.id));
        ids.sort_unstable();
        ids.dedup();
        let candidates = ids
            .into_iter()
            .filter(|&id| entry_copies::candidate(self, movement, &moves, id))
            .map(|id| {
                let object = self.reference(id);
                let choice = entry_copies::chosen_blueprint(
                    self,
                    movement,
                    object,
                    || entry_copies::blueprint_in_world(self, id),
                    |m| self.preview_entry_view(m),
                );
                (object, choice)
            })
            .collect::<Vec<_>>();
        if spec.optional || candidates.is_empty() {
            let mut declined = moves.clone();
            declined[index]
                .copy_preparation
                .get_or_insert_default()
                .done = true;
            if self.visit_entry_copy_choices(declined, seen, emit) {
                return true;
            }
        }
        for (object, choice) in candidates {
            // The deferred exile does not resolve inside funding. Repeated choices
            // with an identical blueprint can share this existential search branch.
            let key = (index, choice.0, choice.2.clone());
            if seen.contains(&key) {
                continue;
            }
            let mut branch = moves.clone();
            entry_copies::apply_choice(&mut branch[index], object, choice);
            seen.push(key);
            if self.visit_entry_copy_choices(branch, seen, emit) {
                return true;
            }
            seen.pop();
        }
        false
    }
}
