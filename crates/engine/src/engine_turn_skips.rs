//! Deterministic coin flips and actual-turn boundaries (CR500.11/614.10).
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CoinFace {
    Heads,
    Tails,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// A simultaneous set shares the first-flip replacement. Sequential
    /// win-or-repeat instructions start a new set for each actual flip.
    fn flip_coin_faces(
        &mut self,
        player: Player,
        count: usize,
    ) -> impl Iterator<Item = CoinFace> + '_ {
        let first = count > 0
            && !std::mem::replace(
                &mut self.state.players[player.index()]
                    .turn_facts
                    .coin_flipped_this_turn,
                true,
            );
        let force_heads = first
            && self.state.static_sources.iter().any(|&id| {
                self.state.objects[id as usize].controller == player
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(fragment, StaticAbilityFragment::FirstCoinFlipsHeads)
                    })
            });
        (0..count).map(move |_| {
            if force_heads || self.state.rng.below(2) == 1 {
                CoinFace::Heads
            } else {
                CoinFace::Tails
            }
        })
    }

    pub(super) fn flip_coins(&mut self, player: Player, coins: u16) -> u64 {
        self.flip_coin_faces(player, usize::from(coins))
            .filter(|&face| face == CoinFace::Heads)
            .count() as u64
    }

    pub(super) fn count_consecutive_coin_wins(&mut self, player: Player) -> u128 {
        let mut wins = 0u128;
        while self.flip_coins(player, 1) == 1 {
            wins = wins.checked_add(1).capacity("consecutive coin wins");
        }
        wins
    }

    pub(super) fn flip_coins_destroy_creatures_except_subtypes(
        &mut self,
        player: Player,
        exempt: &[&str],
    ) {
        let query = self.characteristic_query();
        let creatures: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && query.kinds(id) & 1 != 0
                    && !exempt
                        .iter()
                        .any(|subtype| query.subtypes(id).has(query.definition(id), subtype)))
                .then(|| self.object_ref(id))
            })
            .collect();
        let tails: Vec<_> = self
            .flip_coin_faces(player, creatures.len())
            .zip(creatures)
            .filter_map(|(face, creature)| (face == CoinFace::Tails).then_some(creature))
            .collect();
        self.destroy_objects_outcome(tails);
    }

    pub(super) fn flip_coins_skip_turns(&mut self, item: &SpellView, coins: u16) {
        let heads = self.flip_coins(item.controller, coins);
        if heads == 0 {
            return;
        }
        for player in self.program_players(PlayerSet::Targeted, item) {
            let skips = self
                .state
                .turn_skips
                .get_or_insert_with(|| Box::new([0; 2]));
            skips[player.index()] = skips[player.index()]
                .checked_add(heads)
                .capacity("turn skip count exhausted");
        }
    }

    pub(super) fn skip_next_untap_step(&mut self, player: Player) {
        let skips = self
            .state
            .untap_skips
            .get_or_insert_with(|| Box::new([0; 2]));
        skips[player.index()] = skips[player.index()]
            .checked_add(1)
            .capacity("untap step skip count exhausted");
    }

    pub(super) fn consume_untap_skip(&mut self, player: Player) -> bool {
        let Some(skips) = &mut self.state.untap_skips else {
            return false;
        };
        if skips[player.index()] == 0 {
            return false;
        }
        // CR 614.10a: only one effect can skip this occurrence.
        skips[player.index()] -= 1;
        if **skips == [0; 2] {
            self.state.untap_skips = None;
        }
        true
    }

    /// Check the actual boundary, after cleanup. Removing a provider
    /// before the turn starts leaves every scheduled extra turn intact.
    pub(super) fn extra_turns_replaced(&self) -> bool {
        self.state
            .turn_schedule
            .as_ref()
            .is_some_and(|s| !s.pending.is_empty())
            && self.state.static_sources.iter().any(|&id| {
                self.active_rule_fragment(id, |f| {
                    matches!(f, StaticAbilityFragment::SkipExtraTurns)
                })
            })
    }

    /// CR 614.10a and 616.1. Only one replacement can skip a given turn.
    /// Stop when the affected player can also use a finite skip. The
    /// battlefield cannot change between these choices, so visit it once.
    pub(super) fn skip_pending_extra_turns(&mut self) -> bool {
        let schedule = self
            .state
            .turn_schedule
            .as_mut()
            .or_rollback("extra turn schedule");
        while let Some(turn) = schedule.pending.last() {
            let player = turn.player;
            if self
                .state
                .turn_skips
                .as_ref()
                .is_some_and(|s| s[player.index()] > 0)
            {
                self.state.pending = Pending::SpendTurnSkip { player };
                return false;
            }
            // Without a competing finite skip, the replacement applies to
            // every remaining turn of this insertion.
            schedule.pending.pop();
        }
        true
    }

    pub(super) fn choose_turn_skip(&mut self, spend: bool) {
        let turn = self
            .state
            .turn_schedule
            .as_mut()
            .or_rollback("extra turn schedule")
            .take_one()
            .or_rollback("extra turn to skip");
        if spend {
            let skips = self
                .state
                .turn_skips
                .as_mut()
                .or_rollback("finite turn skip");
            skips[turn.player.index()] -= 1;
        }
        if self.skip_pending_extra_turns() {
            self.finish_turn_transition();
        }
    }

    pub(super) fn advance_to_actual_turn(&mut self) {
        let extra = self
            .state
            .turn_schedule
            .as_ref()
            .is_some_and(|s| !s.pending.is_empty());
        let mut next = self
            .scheduled_next_turn()
            .unwrap_or_else(|| self.state.active.other());
        if extra
            && self
                .state
                .turn_schedule
                .as_ref()
                .is_some_and(|s| s.current.is_some())
        {
            if self.state.turn_skips.as_deref() == Some(&[0; 2]) {
                self.state.turn_skips = None;
            }
            self.state.active = next;
            return;
        }
        if let Some(skips) = self.state.turn_skips.as_mut() {
            // Skip whole alternating cycles in constant time, even for very large
            // accumulated counts. Skipped turns produce no turn events or numbers.
            let cycles = skips[0].min(skips[1]);
            skips[0] -= cycles;
            skips[1] -= cycles;
            if skips[next.index()] > 0 {
                skips[next.index()] -= 1;
                next = next.other();
            }
            if **skips == [0; 2] {
                self.state.turn_skips = None;
            }
        }
        self.state.active = next;
    }
}
