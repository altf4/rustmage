//! Cold owned facts for immediate entries inside a declared cost transaction.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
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
    /// The ordinary overlay borrows a fixed physical arena. Only a projected
    /// creation can add slots or consume the game's reusable token slots.
    pub token_game: Option<Rc<Game>>,
    /// Opt-in restoration origins; these are copy changes, never entry history.
    pub copy_origins: legality_work::Rows<(ObjectRef, Option<u64>)>,
    pub provided_origins: legality_work::Rows<(ObjectRef, Option<u64>)>,
    pub temporary_copies: temporary_copy::Rows,
    pub manifested: legality_work::Rows<(ObjectRef, Card)>,
    pub static_sources: legality_work::Rows<CardId>,
    pub attachment_sources: legality_work::Rows<CardId>,
    pub roles: roles::RoleState,
    pub hand_size: hand_size::HandSizeState,
    pub controls: continuous_control::ControlState,
    pub entry_values: entry_choices::Rows,
    pub order: legality_work::Rows<ObjectRef>,
    /// Every committed entry, independent of whether it provides a timestamped
    /// continuous effect. Power-up and public entry facts use this exact history.
    pub entered: legality_work::Rows<EntryTurnFact>,
    pub craft_materials: legality_work::Rows<(ObjectRef, legality_work::Rows<ObjectRef>)>,
    pub lands_entered: [u64; 2],
    pub battle_protectors: legality_work::Rows<(ObjectRef, Player)>,
}

// These are batch-local. A later projection can lose a provider to a
// copy effect, and must build its own membership using the new rows.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct EntrySources {
    providers: linear::IdSet,
    attachments: linear::IdSet,
}
impl EntrySources {
    fn new(p: &EntryProjection) -> Self {
        let mut result = Self {
            providers: Default::default(),
            attachments: Default::default(),
        };
        legality_work::relation_reads(p.static_sources.len() + p.attachment_sources.len());
        for &id in &p.static_sources {
            result.providers.insert(id);
        }
        for &id in &p.attachment_sources {
            result.attachments.insert(id);
        }
        result
    }
    fn include(&mut self, p: &mut EntryProjection, id: CardId, card: Card) {
        legality_work::relation_reads(1);
        if self.providers.insert(id) {
            p.static_sources.push(id);
        }
        if card.is_attachment_source() && self.attachments.insert(id) {
            p.attachment_sources.push(id);
        }
    }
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
            token_game: None,
            copy_origins: Default::default(),
            provided_origins: Default::default(),
            temporary_copies: w.temporary_copy_rows_state().clone(),
            manifested: w
                .game
                .state
                .manifest
                .as_ref()
                .map_or_else(Default::default, |state| {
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
            static_sources: w.static_sources().into(),
            attachment_sources: w.attachment_sources().into(),
            roles: w.roles().cloned().unwrap_or_default(),
            hand_size,
            controls: w.controls().cloned().unwrap_or_default(),
            entry_values: w.entry_rows().clone(),
            order: Default::default(),
            entered: Default::default(),
            craft_materials: Default::default(),
            lands_entered: std::array::from_fn(|p| w.game.state.players[p].lands_entered_this_turn),
            battle_protectors: Default::default(),
        }
    }
    fn register(&mut self, source: ObjectRef, card: Card, sources: &mut EntrySources) -> u64 {
        self.order.push(source);
        let timestamp = self.roles.next_timestamp();
        sources.include(self, source.card, card);
        self.register_effects(source, card, timestamp)
    }
    pub(super) fn register_at(&mut self, source: ObjectRef, card: Card, timestamp: u64) -> u64 {
        if !self.static_sources.contains(&source.card) {
            self.static_sources.push(source.card);
        }
        if card.is_attachment_source() && !self.attachment_sources.contains(&source.card) {
            self.attachment_sources.push(source.card);
        }
        self.register_effects(source, card, timestamp)
    }
    fn register_effects(&mut self, source: ObjectRef, card: Card, timestamp: u64) -> u64 {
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
            if card.static_fragments().any(|f| {
                matches!(
                    f,
                    F::RemoveAttachedAbilities
                        | F::RemoveLiveAbilities(_)
                        | F::BlankOpposingNamedLands
                        | F::LandsLoseNonmanaAbilities
                        | F::LoyaltyPlaneswalkerCreature
                )
            }) {
                self.roles.ability_removal_sources.push(source);
            }
            if card.static_fragments().any(|f| {
                matches!(
                    f,
                    F::AttachedCharacteristics(_)
                        | F::AttachedCreatureBase(..)
                        | F::LoyaltyPlaneswalkerCreature
                        | F::AttachedChosenColor
                        | F::ControlledArtifactFood(_)
                        | F::OtherCreaturesFood(_)
                        | F::ControlledLandsAllBasicTypes
                        | F::AttachedLandAllBasicTypes
                        | F::AllLandsGainBasicType(_)
                        | F::OtherNonAuraEnchantmentsBecomeCreatures { .. }
                        | F::ControlledNontokenArtifactsAreLands
                        | F::ControlledNontokenCreaturesGainLandType(_)
                        | F::ControlledNonlandPermanentsAreArtifacts
                        | F::NonbasicLandTypeWhileCounter { .. }
                        | F::ControlledNonlandAllColors
                )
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
            self.include_missing_resources(|_, _| true);
        }
    }
    /// An actual return can introduce a new decision, replacement or
    /// trigger. No uncommitted entrant contributes to this declaration.
    pub(super) fn visit_linked_returns(&self, emit: &mut dyn FnMut(&Self) -> bool) -> bool {
        emit(self)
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
                    && !replacements::entry_counter_kind_prohibited(
                        self,
                        CharacteristicWorld::kinds(world, id),
                        movement.controller,
                        CounterKind::PlusOne,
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
        if seed.resource_by_id[movement.before.id as usize] == usize::MAX {
            seed.push_resource(Resource {
                id: movement.before.id,
                attacking: false,
                object: seed.game.state.objects[movement.before.id as usize],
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
                    && source.card.static_fragments().any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                        )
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
        *self = result.or_rollback("deterministic projected life payment");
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
    pub(in crate::engine) fn commit_projected_entries(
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
        let Some(projection) = next.entry_projection.as_ref() else {
            return false;
        };
        let mut entries_at = projection.entered.len();
        let mut granted = Keywords::NONE;
        let mut sources = EntrySources::new(projection);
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
                    if !m.before.is_token() {
                        next.zone_change_turn_history
                            .record_nontoken_death(m.before.controller);
                    }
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
            let row = &mut next.resources[next.resource_by_id[m.before.id as usize]];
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
            let controller = if m.destination == Zone::Battlefield {
                m.controller
            } else {
                o.owner
            };
            Self::set_projected_zone_and_controller(
                &mut next.controlled_permanents,
                o,
                m.destination,
                controller,
            );
            o.generation = o
                .generation
                .checked_add(1)
                .capacity("virtual generation exhausted");
            o.summoning_sick = m.destination == Zone::Battlefield;
            o.flashback = false;
            o.entered_from_cast_spell =
                m.destination == Zone::Battlefield && m.cast_origin.is_some();
            o.entered_kicked = m.destination == Zone::Battlefield && m.kicker_count != 0;
            o.cast_marker = m.cast_marker();
            o.gained_keywords = Keywords::NONE;
            o.text_changes = Default::default();
            o.growth = Stats::default();
            o.counters = m.counters.hot();
            o.used_abilities = 0;
            o.loyalty_usage = LoyaltyUsage::UNUSED;
            o.class_level = 1;
            o.damage = 0;
            o.damaged_this_turn = false;
            o.damage_dealt_this_turn = DamageDealtThisTurn::None;
            o.targeted_this_turn_by = 0;
            o.exerted_this_turn = false;
            o.incarnation_history = IncarnationHistory::EMPTY;
            o.deathtouch_since_sba = false;
            o.attached_to = m.attachment;
            o.attached_to_player = m.player_attachment;
            o.tapped = m.tapped;
            row.attacking = false;
            let source = ObjectRef {
                card: row.id,
                generation: o.generation,
            };
            let Some(projection) = next.entry_projection.as_mut() else {
                return false;
            };
            projection.roles.forget_delved_keywords(m.before.reference);
            if m.destination == Zone::Battlefield && m.delved_keywords != Keywords::NONE {
                projection
                    .roles
                    .record_delved_keywords(source, m.delved_keywords);
            }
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
                // A plain entrant can receive a later grant without having
                // an intrinsic effect in the timestamp order.
                if let Some((_, keywords)) = m.keywords_after {
                    granted = granted.union(keywords);
                }
                projection.entered.push(EntryTurnFact {
                    object: source,
                    controller: o.controller,
                    zombie: false,
                    equipment_or_spacecraft: false,
                    creature_types: Default::default(),
                });
                if let Some(protector) = m.battle_protector {
                    projection.battle_protectors.push((source, protector));
                }
                if let Some(materials) = m.craft_materials.as_deref() {
                    projection.craft_materials.push((source, materials.clone()));
                }
                sources.include(projection, row.id, o.card);
            }
            if m.before.zone == Zone::Stack && !m.cast_added_creature_types.is_empty() {
                subtypes::continue_cast_type_effects(
                    &mut projection.roles,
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
                match next.entry_projection.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .entry_values
                .get_or_insert_default()
                .push(entry_choices::ChoiceRow {
                    object: source,
                    value,
                    origin,
                });
            }
        }
        let Some(projection) = next.entry_projection.as_ref() else {
            return false;
        };
        let first_animation = projection.roles.animations.len();
        let first_grant = projection.roles.keyword_effects.len();
        for &i in order {
            let m = &moves[i];
            if m.skipped || m.destination != Zone::Battlefield {
                continue;
            }
            let source = next.reference(m.before.id);
            let Some(p) = next.entry_projection.as_mut() else {
                return false;
            };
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
            let timestamp = p.register(source, m.before.card, &mut sources);
            if entry_copy
                && let Some(rows) = p.temporary_copies.as_mut()
                && let Some(row) = rows.iter_mut().find(|row| row.object == source)
            {
                row.original_provider_time = Some(timestamp - 1);
                match row.layers.last_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .value
                .provider_timestamp = timestamp;
            }
            keyword_counters::sync_effects(
                &mut p.roles,
                source,
                [0; CounterKind::KEYWORDS.len()],
                CounterAmounts::from(&m.counters).keyword_amounts(),
                Some(timestamp),
            );
            if let Some(animation) = m.animation {
                granted = granted.union(animation.keywords);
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
                    sources.attachments.insert(source.card);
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
                granted = granted.union(Keywords::FLYING);
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::flying_robot_form(source, timestamp));
            }
            if let Some(addition) = m.entry_characteristic_addition() {
                let timestamp = p.roles.next_timestamp();
                p.roles
                    .animations
                    .push(characteristic_layers::characteristic_addition_view(
                        source,
                        timestamp,
                        addition,
                        self.game.state.turn,
                    ));
            } else if let Some((kind, origin)) = m.return_modification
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
                    granted = granted.union(keywords);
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
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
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
                    .or_rollback("entry projection")
                    .roles
                    .next_timestamp()
            });
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some(origin) = m.ghost_vacuum_after
            {
                let recipient = next.reference(m.before.id);
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
                let Some(timestamp) = ghost_timestamp else {
                    return false;
                };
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
                match next.entry_projection.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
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
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
                return_links::apply_skeleton_return(&mut p.roles, recipient, source);
            }
        }
        for m in &moves {
            if !m.skipped && m.destination == Zone::Battlefield && m.has_riot_haste() {
                let recipient = next.reference(m.before.id);
                match next.entry_projection.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .roles
                .grant_riot_haste(recipient);
            }
        }
        // Resolve restrictions only after the entire projected batch has
        // its layer-four types and providers. Keyword counters are independent.
        let prohibitions = ability_evaluation::KeywordProhibitions::for_grant(&next, granted);
        if granted != Keywords::NONE {
            let Some(projection) = next.entry_projection.as_mut() else {
                return false;
            };
            let roles = &mut projection.roles;
            for row in &mut roles.animations[first_animation..] {
                row.keywords = prohibitions.allowed(row.object.card, row.keywords);
            }
            for row in &mut roles.keyword_effects[first_grant..] {
                if matches!(row.origin, KeywordEffectOrigin::Resolution { .. }) {
                    row.keywords = prohibitions.allowed(row.recipient.card, row.keywords);
                }
            }
        }
        for m in &moves {
            if !m.skipped
                && m.destination == Zone::Battlefield
                && let Some((origin, keywords)) = m.keywords_after
            {
                let recipient = next.reference(m.before.id);
                let keywords = prohibitions.allowed(recipient.card, keywords);
                if keywords == Keywords::NONE {
                    continue;
                }
                let turn = next.game.state.turn;
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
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
                let row = &mut next.resources[next.resource_by_id[recipient.card as usize]];
                row.object.gained_keywords = row.object.gained_keywords.union(keywords);
            }
        }
        for m in &moves {
            if !m.skipped {
                match next.entry_projection.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .hand_size
                .forget(m.before.reference);
            }
        }
        for i in Game::hand_entry_order_for(&moves, order, next.active) {
            let m = &moves[i];
            let source = next.reference(m.before.id);
            match next.entry_projection.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .hand_size
            .register(source, m.before.card);
        }
        let mut controlled = None;
        for m in &moves {
            if m.skipped || m.destination != Zone::Battlefield || !m.before.card.controls_attached()
            {
                continue;
            }
            if let Some(target) = m.attachment {
                let controller = next.object(target.card).controller;
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
                let bases = controlled.get_or_insert_with(|| {
                    let mut seen = linear::IdSet::default();
                    for row in &p.controls.bases {
                        seen.insert(linear::identity(Some(row.object)));
                    }
                    seen
                });
                if bases.insert(linear::identity(Some(target))) {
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
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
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
                let Some(p) = next.entry_projection.as_mut() else {
                    return false;
                };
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
        next.refresh_control_projection();
        next.prune_source_linked_projection();
        next.refresh_designation_projection();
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
            next.resources[next.resource_by_id[source.card as usize]]
                .object
                .attached_to = Some(recipient);
            let Some(p) = next.entry_projection.as_mut() else {
                return false;
            };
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
        next.refresh_designation_projection();
        // All simultaneous entrants see the same settled control and type
        // layers. Share their subtype provider index before writing history.
        let arrivals = ability_evaluation::during_visit(&next, || {
            legality_work::rows(&moves)
                .iter()
                .filter(|m| !m.skipped && m.destination == Zone::Battlefield)
                .map(|m| {
                    let id = m.before.id;
                    let source = next.reference(id);
                    let kinds = CharacteristicWorld::kinds(&next, id);
                    let controller = next.object(id).controller;
                    let creature_types = if kinds & (1 | 128) != 0 {
                        entry_history::EntryCreatureTypes::capture(
                            next.definition(id),
                            next.subtypes(id),
                        )
                        .0
                    } else {
                        Default::default()
                    };
                    (m, source, kinds, controller, creature_types)
                })
                .collect::<Vec<_>>()
        });
        for (m, source, kinds, controller, creature_types) in arrivals {
            let Some(projection) = next.entry_projection.as_mut() else {
                return false;
            };
            // The final control layer may differ from the movement's initial controller.
            // The first pass appended exactly one record per non-skipped
            // battlefield movement, in this same order.
            let entry = &mut projection.entered[entries_at];
            debug_assert_eq!(entry.object, source);
            entries_at += 1;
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
            counter_placement_history::record_entry(
                &mut next.counter_placement_history,
                source,
                m.controller,
                &m.counters,
                m.tribute,
                on_creature,
            );
        }
        next.visit_synced_bound_faces(&mut |world| {
            if moves
                .iter()
                .any(|movement| movement.post_entry_counters.is_some())
            {
                world.visit_post_entry_counter_events(&moves, emit)
            } else {
                emit(world)
            }
        })
    }
    fn visit_post_entry_counter_events(
        &self,
        moves: &[entries::EntryMove],
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let mut changes = Vec::new();
        for movement in moves {
            let Some((player, amounts)) = movement.post_entry_counters else {
                continue;
            };
            if movement.skipped || movement.destination != Zone::Battlefield {
                continue;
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
            if !replacements::counter_outcomes(
                self,
                &placement,
                &mut Vec::new(),
                &|p| p.clone(),
                &mut |amount| {
                    changes.push((object, amount.clone(), player));
                    true
                },
            ) {
                return false;
            }
        }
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
            next.resources[next.resource_by_id[object.card as usize]]
                .object
                .counters = total.hot();
            live_counters::set(&mut next.named_counters, *object, total.into_named());
            keyword_counters::sync_effects(
                &mut match next.entry_projection.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .roles,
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
        emit(&next)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Only the active payment continuation has costs to check. A new
    /// trigger or a prepaid target declaration has no funding goal here.
    pub(in crate::engine) fn current_cast_costs_fundable(&self) -> Option<bool> {
        let a = self.state.announcing.as_ref().filter(|a| {
            a.pay_window
                && !a.trigger
                && matches!(
                    a.item.kind,
                    StackKind::Spell | StackKind::ActivatedAbility { .. }
                )
        })?;
        Some(self.choice_hint(|| {
            let transaction = a.cast_costs.as_ref().is_some_and(|c| c.mana_closed);
            let nested = self
                .state
                .mana_announcement_stack
                .as_deref()
                .and_then(|frames| frames.split_last())
                .filter(|_| a.production.is_some());
            let (world, goal) = if a.mana_output.is_some() {
                // The owned child has already paid. Its continuation is a frozen
                // parent declaration or a non-announcement resume, never its costs.
                (self.paid_mana_parent_world(a), None)
            } else if transaction {
                (self.cast_cost_world(a), None)
            } else if let Some((parent, _)) = nested {
                let goal = self.funding_goal(&parent.announcement);
                let mut world = FundingState::from_game_with_convoke(
                    self,
                    &goal,
                    parent.announcement.item.kind == StackKind::Spell
                        && convoke::item_potential(self, &parent.announcement.item),
                );
                world.set_purpose(self.purpose_for_item(&parent.announcement.item));
                world.set_payment_context(&parent.announcement);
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
            let complete = |w: &FundingState<'_>| {
                if a.mana_output.is_some() {
                    w.visit_paid_mana_output(a, None, &mut |completed| {
                        completed.paid_mana_parent_fundable(a)
                    })
                } else if let Some(goal) = &goal {
                    w.visit_paid_mana_output(a, None, &mut |completed| completed.reachable(goal))
                } else {
                    w.cost_completion()
                }
            };
            complete(&world)
        }))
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
            || replacements::counter_kind_prohibited(self, object, kind)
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
                next.resources[next.resource_by_id[object.card as usize]]
                    .object
                    .counters = total.hot();
                live_counters::set(&mut next.named_counters, object, total.into_named());
                keyword_counters::sync_effects(
                    &mut next
                        .entry_projection
                        .as_mut()
                        .or_rollback("entry projection")
                        .roles,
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
                next.refresh_designation_projection();
                emit(&next)
            },
        )
    }
    pub(super) fn visit_applied(
        &self,
        step: &FundingMove,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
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
                self.visit_mana_after_life(step, definition, Some(paid), emit)
            });
        }
        self.visit_mana_after_life(step, definition, None, emit)
    }

    fn visit_mana_after_life(
        &self,
        step: &FundingMove,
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
                    exile_damaged_if_dies_this_turn: false,
                    exile_damaged_creatures_only: false,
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
            let (bonus, tap_source) = next.apply(step, self, false, paid);
            let receipt = bonus.with_event_effects(&next, self.actor, tap_source);
            if let Some(production) = next.singleton_output(step, &receipt)
                && let Some(replaced) = receipt.singleton_replaced_production(production)
                && let Some(bonus) = receipt.singleton(replaced)
                && next.completed_mana_fits(replaced, bonus.total)
            {
                next.add_funding_output(step, &bonus, replaced);
                return next.visit_mana_followup(counter_followup, emit);
            }
            return next.visit_output(step, &receipt, counter_followup, emit);
        }
        let external = if let Some(external) = &step.external {
            let source = &self.resources[step.resource];
            let card = step.frozen.as_ref().map_or_else(
                || step.self_grant.map_or(source.object.card, |g| g.0),
                |f| f.definition,
            );
            let ability = step.borrowed.map_or_else(
                || card.activation(step.ability.or_rollback("ability")),
                |b| b.rules(),
            );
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
        let (bonus, tap_source) = next.apply(step, self, true, paid);
        let departed = source.object.zone != next.object(source.id).zone;
        let destination = next.object(source.id).zone;
        if departed {
            let object = &mut next.resources[step.resource].object;
            let controller = object.controller;
            Self::set_projected_zone_and_controller(
                &mut next.controlled_permanents,
                object,
                source.object.zone,
                controller,
            );
        }
        // The staged source remains present until a replacement plan commits.
        next.refresh_control_projection();
        next.prune_source_linked_projection();
        next.refresh_designation_projection();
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
                            let output = bound.output.as_mut().or_rollback("scaled mana output");
                            output.recipe = output.recipe.with_sacrifice_mana_value(value);
                            bound
                        });
                        let step = bound_step.as_ref().unwrap_or(step);
                        let bonus = bonus.with_event_effects(world, self.actor, tap_source);
                        world.visit_output(step, &bonus, counter_followup, emit)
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
                            .resource_by_id
                            .get(object.card as usize)
                            .and_then(|&index| next.resources.get_mut(index))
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
            .or_rollback("entry projection")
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
                .or_rollback("entry projection")
                .temporary_copies
                .get_or_insert_default()
                .push(row);
            return;
        }
        let target = &mut self.resources[self.resource_by_id[object.card as usize]].object;
        let recipe = row
            .materialize_into(target, Some(row.active()), None)
            .or_rollback("the chosen entry copy has an active layer");
        if let Some(rows) = self.copy_recipes.as_mut() {
            rows.retain(|row| row.object != object);
        }
        let recipes = self.copy_recipes.get_or_insert_default();
        let index = recipes.partition_point(|row| row.object.card < object.card);
        recipes.insert(index, copies::CopyRow { object, recipe });
        let p = self
            .entry_projection
            .as_mut()
            .or_rollback("entry projection");
        p.copy_origins.retain(|(source, _)| *source != object);
        p.copy_origins.push((object, Some(origin)));
        linear::order(&mut p.copy_origins, |(r, _)| linear::identity(Some(*r)));
        p.temporary_copies.get_or_insert_default().push(row);
    }
}
