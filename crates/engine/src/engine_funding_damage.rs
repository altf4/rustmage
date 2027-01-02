//! Damage from a mana ability resolves before its enclosing cost can be paid.
use super::*;

/// Lazy copy-on-write overlay. Pure mana production never allocates or scans damage history.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Hash, PartialEq, Eq)]
pub(super) struct DamageHistory {
    sources: [legality_work::Rows<ObjectRef>; 2],
    pub(super) damage_to_players: legality_work::Rows<PlayerDamageHistoryView>,
    received_noncombat: [u128; 2],
    received_total: [u128; 2],
    by_color: [[u128; 5]; 2],
    permanents: Option<SharedVec<event_counter_core::PermanentDamageRecord>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DamageHistory {
    fn from_game(game: &Game) -> Self {
        let players = [Player::P0, Player::P1];
        Self {
            sources: players.map(|p| game.damage_turn_facts(p).sources.into()),
            damage_to_players: game.damage_to_players_this_turn().into(),
            received_total: players.map(|p| game.damage_turn_facts(p).received_total),
            received_noncombat: players
                .map(|p| game.damage_turn_facts(p).received_noncombat_amount),
            by_color: game
                .state
                .players
                .each_ref()
                .map(|p| p.noncombat_damage_dealt_by_color_this_turn),
            permanents: game.state.permanent_damage_history.clone(),
        }
    }

    pub(super) fn player(&self, player: Player) -> turn_facts::PlayerDamageTurn<'_> {
        let seat = player.index();
        turn_facts::PlayerDamageTurn {
            sources: &self.sources[seat],
            received_noncombat: self.received_noncombat[seat] != 0,
            received_noncombat_amount: self.received_noncombat[seat],
            received_total: self.received_total[seat],
            dealt_by_color: &self.by_color[seat],
        }
    }

    fn write_to(&self, game: &mut Game) {
        let history = game.turn_event_history_mut();
        history.damage_sources.clone_from(&self.sources);
        history.noncombat_damage_received = self.received_noncombat;
        history
            .damage_to_players
            .clone_from(&self.damage_to_players);
        game.state
            .permanent_damage_history
            .clone_from(&self.permanents);
        for (seat, player) in game.state.players.iter_mut().enumerate() {
            player.damage_received_this_turn = self.received_total[seat];
            player.noncombat_damage_dealt_by_color_this_turn = self.by_color[seat];
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    pub(super) fn live_damage_exile(&self, object: ObjectRef) -> bool {
        let history = self.damage_history.as_ref().map_or_else(
            || self.game.state.permanent_damage_history.as_ref(),
            |history| history.permanents.as_ref(),
        );
        death_exile::live_damage_exile(self, history, object)
    }

    pub(in crate::engine) fn projected_event_game(&self) -> Game {
        let mut game = self.game().clone();
        game.state.day_night = self.day_night;
        if let Some(history) = &self.damage_history {
            history.write_to(&mut game);
        }
        game.state.cast_rollback = None;
        game.state.replacements = None;
        game.state.resolving = None;
        game.state.announcing = None;
        game.state.pending = Pending::Priority;
        game.state.named_counters = self.named_counters.clone();
        game.state.copy_recipes = self.copy_recipes.clone();
        game.state.counter_placement_history = self.counter_placement_history.clone();
        game.state.static_sources = self.static_sources().to_vec().into();
        game.state.attachment_sources = self.attachment_sources().to_vec().into();
        game.state.roles = self.roles().cloned().map(Box::new);
        game.state.controls = self.controls().cloned().map(Box::new);
        if let Some(p) = &self.entry_projection {
            game.state.entry_values = p.entry_values.clone();
            game.state.temporary_copies = p.temporary_copies.clone();
            game.state.entered_this_turn = Some(p.entered.to_vec().into());
            game.state.battle_protectors = Some(p.battle_protectors.to_vec().into());
        }
        game.state.creatures_died_this_turn = self.creatures_died;
        game.state.nontoken_creatures_died_this_turn = self.nontoken_creatures_died;
        game.state.non_zombie_creature_died_this_turn = self.non_zombie_creature_died;
        game.state.void_active_this_turn = self.void_active_this_turn;
        game.turn_event_history_mut().set_projected_cost_events(
            self.zone_change_turn_history.clone(),
            self.plus_one_counter_recipients,
        );
        // Borrow the paged arena once. Indexing ObjectStore mutably per
        // resource would charge the whole arena for each projected object.
        if !self.resources.is_empty() {
            let mut changed = Vec::new();
            let objects = &mut *game.state.objects;
            for r in &self.resources {
                // A mutable slot access detaches its page and invalidates
                // the zone index, even when the value is identical.
                let old = &objects[r.id as usize];
                if *old == r.object {
                    continue;
                }
                if (old.zone, old.card) != (r.object.zone, r.object.card) {
                    changed.push(r.id);
                }
                objects[r.id as usize] = r.object;
            }
            // Projection bypasses the normal zone and face transitions.
            // Refresh the observer list after releasing the arena borrow.
            for &id in legality_work::rows(&changed) {
                game.state.entry_observers.forget(id);
                game.register_entry_observer(id);
            }
        }
        for player in [self.actor, self.actor.other()] {
            let state = &mut game.state.players[player.index()];
            state.life = self.life(player);
            state.controlled_creatures_died_this_turn =
                self.controlled_creatures_died[player.index()];
            state.cards_left_graveyard_this_turn = self.graveyard_left[player.index()];
            state.food_sacrificed_this_turn = self.food_sacrificed[player.index()];
            state.permanents_sacrificed_this_turn = self.permanents_sacrificed[player.index()];
            state.enduring_story = self.enduring_story[player.index()];
            state.citys_blessing = self.citys_blessing[player.index()];
            state.turn_facts.exhaust_activated_this_turn = self.exhaust_activated[player.index()];
            state.turn_facts.artifact_activated_this_turn = self.artifact_activated[player.index()];
            state.turn_facts.permanent_left_battlefield =
                self.permanent_left_battlefield[player.index()];
            state.life_lost_this_turn = self.life_lost[player.index()];
            state.life_gained_this_turn = self.life_gained[player.index()];
            state
                .library
                .retain(|&id| self.object(id).zone == Zone::Library);
        }
        game
    }

    pub(super) fn after_projected_event(&self, result: &Game) -> Self {
        let mut next = self.clone();
        next.prepare_entry_projection();
        next.day_night = result.state.day_night;
        for r in &mut next.resources {
            let object = &result.state.objects[r.id as usize];
            if (r.object.zone, r.object.controller) != (object.zone, object.controller) {
                Self::set_projected_zone_and_controller(
                    &mut next.controlled_permanents,
                    &mut r.object,
                    object.zone,
                    object.controller,
                );
            }
            r.object = *object;
        }
        next.citys_blessing = result
            .state
            .players
            .each_ref()
            .map(|player| player.citys_blessing);

        next.named_counters = result.state.named_counters.clone();
        next.plus_one_counter_recipients = result.plus_one_counter_recipients();
        next.counter_placement_history = result.state.counter_placement_history.clone();
        let projected = next
            .entry_projection
            .as_mut()
            .or_rollback("entry projection");
        next.copy_recipes = result.state.copy_recipes.clone();
        projected.static_sources = result.state.static_sources.as_slice().into();
        projected.attachment_sources = result.state.attachment_sources.as_slice().into();
        projected.temporary_copies = result.state.temporary_copies.clone();
        projected.controls = result
            .state
            .controls
            .as_deref()
            .cloned()
            .unwrap_or_default();
        projected.roles = result.state.roles.as_deref().cloned().unwrap_or_default();
        next.life = result.state.players[next.actor.index()].life;
        next.other_life = result.state.players[next.actor.other().index()].life;
        next.life_lost = result
            .state
            .players
            .each_ref()
            .map(|p| p.life_lost_this_turn);
        next.life_gained = result
            .state
            .players
            .each_ref()
            .map(|p| p.life_gained_this_turn);
        next
    }

    /// Keep earlier resource indices stable when a token consumes a free slot
    /// or extends the object table. Free slots can be absent from the overlay.
    pub(super) fn after_projected_tokens(&self, result: &Game) -> Self {
        let mut next = self.after_projected_event(result);
        let existing = next.resource_by_id.len();
        let free = &self.game().state.free_tokens;
        let reused = free.len().saturating_sub(result.state.free_tokens.len());
        let recycled = free.iter().rev().take(reused).map(|&id| id as usize);
        for index in recycled.chain(existing..result.state.objects.len()) {
            let object = &result.state.objects[index];
            if index >= existing {
                next.resource_by_id.push(usize::MAX);
                next.unblocked.push(false);
            } else {
                next.unblocked[index] = false;
                let slot = next.resource_by_id[index];
                if slot != usize::MAX {
                    // after_projected_event already updated this slot and its count.
                    next.resources[slot].attacking = false;
                    continue;
                }
            }
            if object.zone == Zone::Battlefield {
                next.controlled_permanents[object.controller.index()] += 1;
            }
            next.push_resource(Resource {
                id: index as CardId,
                object: *object,
                attacking: false,
            });
        }
        for attacker in &result.state.attackers {
            let id = attacker.card as usize;
            if id >= existing || self.object(attacker.card).zone == Zone::Outside {
                let slot = next.resource_by_id[id];
                next.resources[slot].attacking = true;
                next.unblocked[id] = !attacker.blocked;
            }
        }
        let projected = next
            .entry_projection
            .as_mut()
            .or_rollback("entry projection");
        projected.entered = result
            .state
            .entered_this_turn
            .as_ref()
            .map_or_else(Default::default, |rows| rows.as_slice().into());
        projected.entry_values = result.state.entry_values.clone();
        projected.lands_entered = result
            .state
            .players
            .each_ref()
            .map(|p| p.lands_entered_this_turn);
        projected.token_game = Some(Rc::new(result.clone()));
        next.zone_change_turn_history = result.zone_change_turn_history();
        next.enduring_story = result.state.players.each_ref().map(|p| p.enduring_story);
        next
    }

    /// A zone change can expose a previously suppressed bound ability, even
    /// when the entrant or departing permanent had no bound ability itself.
    pub(super) fn visit_synced_bound_faces(&self, emit: &mut dyn FnMut(&Self) -> bool) -> bool {
        let sources = || {
            self.game
                .state
                .bound_sources
                .iter()
                .flat_map(|ids| ids.iter().copied())
                .chain(
                    self.entry_projection
                        .iter()
                        .flat_map(|entry| entry.entered.iter().map(|e| e.object.card)),
                )
                // The live game can have no bound provider at all while a
                // temporary copy covers the physical daybound creature.
                .chain(
                    self.entry_projection
                        .iter()
                        .flat_map(|entry| entry.copy_origins.iter().map(|(object, _)| object.card)),
                )
                .filter(|&id| {
                    self.object(id).zone == Zone::Battlefield
                        && self.object(id).card.bound_face().is_some()
                })
        };
        if !sources().any(|id| {
            self.object(id).card.bound_face() != self.day_night
                && self.printed_abilities_available(id)
        }) {
            return emit(self);
        }
        // Synchronizing the faces may open more transform choices.
        auto_tap::limits::manual_only();
        let mut sources: Vec<_> = sources().collect();
        linear::order(&mut sources, |&id| u128::from(id));
        sources.dedup();
        let mut game = self.projected_event_game();
        game.state.bound_sources = Some(sources.into());
        game.sync_bound_faces();
        visit_choices(&game, &mut |result| {
            emit(&self.after_projected_event(result))
        })
    }

    pub(super) fn visit_projected_life_gain_events(
        &self,
        gains: &[(Player, u16)],
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let game = self.projected_event_game();
        game.visit_projected_event(
            &|branch| {
                for &(player, amount) in gains {
                    branch.gain_life(player, i128::from(amount));
                }
            },
            &mut |branch| {
                visit_choices(branch, &mut |result| {
                    result.outcome().is_none() && emit(&self.after_projected_event(result))
                })
            },
        )
    }

    /// This is the projected outcome of a selected manual mana ability.
    pub(super) fn visit_mana_life_loss(
        self,
        amount: i128,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        let game = self.projected_event_game();
        game.visit_projected_event(
            &|branch| branch.lose_life_simultaneously_from_mana(amount),
            &mut |branch| {
                visit_choices(branch, &mut |result| {
                    result.outcome().is_none() && emit(&self.after_projected_event(result))
                })
            },
        )
    }

    pub(super) fn visit_mana_damage(
        mut self,
        source: ObjectRef,
        last_known: Option<DamageSource>,
        amount: i32,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        // Most lands deal one ordinary damage. A life-payment replacement never
        // applies to damage, and zero life is legal during a casting proposal.
        if self.static_sources().is_empty()
            && self.roles().is_none()
            && !self.game.state.damage_prevention_prohibited
            && let Some(idx) = self.resources.iter().position(|r| r.id == source.card)
            && self.reference(source.card) == source
            && self.object(source.card).zone == Zone::Battlefield
            && !characteristic_query::CharacteristicQuery::in_world(&self)
                .keywords(source.card)
                .contains(Keywords::LIFELINK)
        {
            let controller = self.resources[idx].object.controller;
            let colors = CharacteristicWorld::colors(&self, source.card);
            let history = Rc::make_mut(
                self.damage_history
                    .get_or_insert_with(|| Rc::new(DamageHistory::from_game(self.game))),
            );
            let sources = &mut history.sources[controller.index()];
            if let Err(index) = sources.binary_search(&source) {
                sources.insert(index, source);
            }
            event_counter_core::add_player_damage(
                &mut history.damage_to_players,
                source,
                self.actor,
                amount as u128,
            );
            let received = &mut history.received_noncombat[self.actor.index()];
            *received = received
                .checked_add(amount as u128)
                .capacity("noncombat damage total exhausted");
            let received = &mut history.received_total[self.actor.index()];
            *received = received
                .checked_add(amount as u128)
                .capacity("player damage total exhausted");
            damage_triggers::add_noncombat_color_totals(
                &mut history.by_color[controller.index()],
                colors,
                amount as u128,
            );
            let object = &mut self.resources[idx].object;
            object.turn_history.record_damage_dealt(false);
            object.incarnation_history.record_damage(false);
            self.life = self
                .life
                .checked_sub(i128::from(amount))
                .capacity("life representation exhausted");
            let lost = &mut self.life_lost[self.actor.index()];
            *lost = lost
                .checked_add(amount as u128)
                .capacity("life lost this turn representation exhausted");
            return emit(&self);
        }

        // Rare replacement interactions use the same damage, redirection, shield
        // and lifelink routines as a committed action. SBAs wait for priority.
        let game = self.projected_event_game();
        let event = DamageEvent {
            source: if game.object_ref(source.card) == source {
                game.damage_source(source.card)
            } else {
                match last_known {
                    Some(value) => value,
                    None => return false,
                }
            },
            target: Target::Player(self.actor),
            amount: i128::from(amount),
            combat: false,
            preventable: true,
        };
        game.visit_projected_event(
            &|branch| {
                branch.apply_mana_damage(event);
                branch.advance_replacements(false);
            },
            &mut |branch| {
                visit_choices(branch, &mut |result| {
                    if result.outcome().is_some() {
                        return false;
                    }
                    let mut next = self.after_projected_event(result);
                    next.damage_history = Some(Rc::new(DamageHistory::from_game(result)));
                    emit(&next)
                })
            },
        )
    }
}

// A pending replacement or transform belongs to the actual player.
fn visit_choices(game: &Game, emit: &mut dyn FnMut(&Game) -> bool) -> bool {
    game.state.replacements.is_none() && game.state.transform_choices.is_none() && emit(game)
}
