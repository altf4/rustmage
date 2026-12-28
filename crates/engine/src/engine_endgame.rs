//! Live terminal restrictions and the existing turn's explicit cleanup boundary.
use super::*;
use crate::cards::StaticAbilityFragment;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn cant_lose_game(&self, player: Player) -> bool {
        self.state.static_sources.iter().any(|&id| {
            self.state.objects[id as usize].controller == player
                && self.active_rule_fragment(id, |fragment| {
                    matches!(fragment, StaticAbilityFragment::CantLoseGame)
                })
        }) || self.opponents_cant_win(player)
    }

    fn opponents_cant_win(&self, player: Player) -> bool {
        let mut emblem_subtypes = std::collections::BTreeSet::new();
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.controller != player {
                continue;
            }
            if source.zone == Zone::Command && source.card.is_emblem() {
                for group in source.card.static_ability_groups() {
                    for fragment in group.fragments {
                        if let StaticAbilityFragment::EmblemCantLoseGameAndOpponentsCantWinWhileControlsPlaneswalkerSubtype(subtype) = *fragment {
                            emblem_subtypes.insert(subtype);
                        }
                    }
                }
            } else if self.active_rule_fragment(id, |fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::CantLoseGameAndOpponentsCantWin
                )
            }) {
                return true;
            }
        }

        let query = self.characteristic_query();
        self.state
            .objects
            .iter()
            .enumerate()
            .any(|(index, object)| {
                let id = index as CardId;
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && (query
                        .keywords(id)
                        .contains(Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN)
                        || (!emblem_subtypes.is_empty()
                            && ability_world::CharacteristicWorld::kinds(&query, id)
                                & crate::cards::PLANESWALKER_KIND
                                != 0
                            && emblem_subtypes.iter().any(|subtype| {
                                ability_world::CharacteristicWorld::subtypes(&query, id)
                                    .has(object.card, subtype)
                            })))
            })
    }
    pub(super) fn allowed_game_losses(&self, mut lost: [bool; 2]) -> [bool; 2] {
        for player in [Player::P0, Player::P1] {
            if lost[player.index()] && self.cant_lose_game(player) {
                lost[player.index()] = false;
            }
        }
        lost
    }
    pub(super) fn state_based_game_losses(&self) -> [bool; 2] {
        let lost = [Player::P0, Player::P1].map(|player| {
            let state = &self.state.players[player.index()];
            state.poison_counters >= 10
                || state.attempted_empty_draw
                || (state.life <= 0
                    && !self.state.static_sources.iter().any(|&id| {
                        self.state.objects[id as usize].controller == player
                            && self.active_rule_fragment(id, |fragment| {
                                matches!(
                                    fragment,
                                    StaticAbilityFragment::CantLoseFromNonpositiveLife
                                )
                            })
                    }))
        });
        self.allowed_game_losses(lost)
    }
    /// Call with already frozen, permitted losses for one simultaneous event.
    pub(super) fn commit_game_losses(&mut self, lost: [bool; 2]) {
        self.state.outcome = match lost {
            [true, true] => Some(Outcome::Draw),
            [true, false] => Some(Outcome::Winner(Player::P1)),
            [false, true] => Some(Outcome::Winner(Player::P0)),
            _ => None,
        };
        if self.state.outcome.is_some() {
            self.state.pending = Pending::Terminal;
        }
    }
    pub(super) fn try_win_game(&mut self, player: Player) {
        if !self.opponents_cant_win(player.other()) {
            self.state.outcome = Some(Outcome::Winner(player));
            self.state.pending = Pending::Terminal;
        }
    }
    pub(super) fn distinct_subtype_names(&self, player: Player, subtype: &str) -> usize {
        let mut names = std::collections::BTreeSet::new();
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.zone == Zone::Battlefield
                && object.controller == player
                && self.has_subtype(id as CardId, subtype)
            {
                let name = self.object_name(id as CardId);
                if !name.is_empty() {
                    names.insert(crate::card_names::comparison_key(name));
                }
            }
        }
        names.len()
    }
    pub(super) fn end_turn_effect(&mut self) {
        // Preexisting waiting triggers cease. Triggers caused by this process survive.
        self.state.pending_triggers.clear();
        self.state.ordering_triggers.clear();
        self.abandon_copy_continuations();
        self.abandon_linked_choices();
        self.finish_paradigm_copy_offer();
        self.state.resolution_free_casts = None;
        // Include the currently resolving spell and any physical spell incarnation.
        let spells: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.zone == Zone::Stack)
            .map(|(id, _)| id as CardId)
            .collect();
        let exile = self.move_objects_raw(&spells, Zone::Exile);
        self.state.stack.clear();
        self.state.resolving = None;
        self.state.announcing = None;
        self.state.entry_batch = None;
        self.state.replacements = None;
        self.state.mobilize = None;
        self.state.saddle_payment = None;
        if let Some(crew) = &mut self.state.crew {
            crew.payment = None;
        }
        self.finish_zone_events(&exile, &[]);
        self.queue_state_triggers();
        self.state.ending_turn = true;
        self.give_priority();
        // apply_transaction performs SBAs before permitting cleanup to begin.
    }
    /// Defer trigger stacking while a pre-cleanup SBA choice remains outstanding.
    pub(super) fn continue_ending_turn(&mut self) -> bool {
        if !self.state.ending_turn {
            return false;
        }
        if self.state.outcome.is_some() || self.state.sba_batch.is_some() {
            return true;
        }
        // CR725.1c-d checks SBAs before ending the current combat step.
        self.state.attackers.clear();
        self.state.blocking.clear();
        self.state.blocks.clear();
        self.state.selected_attackers.clear();
        self.clear_block_declaration();
        self.state.first_strikers.clear();
        self.state.hits.clear();
        self.state.damage_choices.clear();
        self.state.attack_declared = false;
        self.state.ending_turn = false;
        self.end_player_control_combat();
        if let Some(rules) = &mut self.state.combat_rules {
            rules.clear_phase_schedule();
        }
        self.clear_step_mana(false, true);
        self.state.step = Step::Cleanup;
        if self.above_hand_limit(self.state.active, 0) {
            self.state.pending = Pending::Discard;
            return true;
        }
        self.finish_cleanup();
        false
    }
}
