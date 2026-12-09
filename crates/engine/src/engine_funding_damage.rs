//! Damage from a mana ability resolves before its enclosing cost can be paid.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    pub(super) fn visit_mana_damage(
        mut self,
        source: ObjectRef,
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
            && !self
                .keywords(&self.resources[idx])
                .contains(Keywords::LIFELINK)
        {
            self.resources[idx].object.dealt_damage_this_turn = true;
            self.resources[idx].object.dealt_damage_this_incarnation = true;
            self.life -= i128::from(amount);
            self.life_lost[self.actor.index()] = true;
            return emit(&self);
        }

        // Rare replacement interactions use the same damage, redirection, shield
        // and lifelink routines as a committed action. SBAs wait for priority.
        let mut game = self.game.clone();
        game.state.cast_rollback = None;
        game.state.replacements = None;
        game.state.resolving = None;
        game.state.announcing = None;
        game.state.pending = Pending::Priority;
        game.state.named_counters = self.named_counters.clone();
        game.state.copy_recipes = self.copy_recipes.clone();
        game.state.counter_placement_history = self.counter_placement_history.clone();
        game.state.static_sources = self.static_sources().to_vec();
        game.state.attachment_sources = self.attachment_sources().to_vec();
        game.state.roles = self.roles().cloned().map(Box::new);
        game.state.controls = self.controls().cloned().map(Box::new);
        if let Some(p) = &self.entry_projection {
            game.state.entry_values = Some(p.entry_values.clone().into());
            game.state.temporary_copies = p.temporary_copies.clone();
            game.state.entered_this_turn = Some(p.entered.clone().into());
            game.state.battle_protectors = Some(p.battle_protectors.clone().into());
        }
        for r in &self.resources {
            game.state.objects[r.id as usize] = r.object.clone();
        }
        for player in [self.actor, self.actor.other()] {
            let state = &mut game.state.players[player.index()];
            state.life = self.life(player);
            state.life_lost_this_turn = state
                .life_lost_this_turn
                .max(u128::from(self.life_lost[player.index()]));
            state.life_gained_this_turn = state
                .life_gained_this_turn
                .max(u128::from(self.life_gained[player.index()]));
            state
                .library
                .retain(|&id| self.object(id).zone == Zone::Library);
        }
        let event = DamageEvent {
            source: game.damage_source(source.card),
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
                    let mut next = self.clone();
                    next.prepare_entry_projection();
                    for r in &mut next.resources {
                        r.object = result.state.objects[r.id as usize].clone();
                    }
                    next.named_counters = result.state.named_counters.clone();
                    next.counter_placement_history = result.state.counter_placement_history.clone();
                    let projected = next.entry_projection.as_mut().unwrap();
                    projected.roles = result.state.roles.as_deref().cloned().unwrap_or_default();
                    next.life = result.state.players[next.actor.index()].life;
                    next.other_life = result.state.players[next.actor.other().index()].life;
                    next.life_lost = result
                        .state
                        .players
                        .each_ref()
                        .map(|p| p.life_lost_this_turn > 0);
                    next.life_gained = result
                        .state
                        .players
                        .each_ref()
                        .map(|p| p.life_gained_this_turn > 0);
                    emit(&next)
                })
            },
        )
    }
}

fn visit_choices(game: &Game, emit: &mut dyn FnMut(&Game) -> bool) -> bool {
    if game.state.replacements.is_none() {
        return emit(game);
    }
    let actor = game.semantic_actor().expect("affected player");
    game.visit_replacement_actions(&mut |action| {
        game.visit_projected_event(
            &|branch| {
                branch.apply_legal(actor, action.clone());
                branch.advance_replacements(false);
            },
            &mut |next| visit_choices(next, emit),
        )
    })
}
