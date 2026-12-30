//! Owned sequencing for the Investigate keyword action.

use super::*;
use crate::cards::{AmountValue, PlayerSet, TriggerCondition};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InvestigationSequence {
    pub recipients: u8,
    pub remaining: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn run_investigate(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        clue: Card,
        amount: AmountValue,
    ) {
        let seats = [self.state.active, self.state.active.other()];
        let prior = self.state.active_resolution_mut().investigate.take();
        let (recipients, remaining) = if let Some(pending) = prior {
            // Token replacement and entry have finished before the program
            // revisits this instruction, even when they produced no Clue.
            self.finish_investigation(seats, pending.recipients);
            (pending.recipients, pending.remaining)
        } else {
            let amount = u32::try_from(self.item_amount(amount, item))
                .capacity("investigation count exhausted");
            if amount == 0 {
                return;
            }
            let recipients = self
                .program_players(players, item)
                .fold(0, |set, player| set | 1 << player.index());
            (recipients, amount)
        };
        if remaining == 0 || recipients == 0 {
            return;
        }
        let resolution = self.state.active_resolution_mut();
        resolution.investigate = Some(InvestigationSequence {
            recipients,
            remaining: remaining - 1,
        });
        resolution.pc -= 1;
        if recipients == 0b11 {
            // A single instruction can have simultaneous recipients, while
            // successive iterations must make distinct creation proposals.
            self.stage_simultaneous_token_creation(
                &seats,
                TokenGroupView {
                    token: clue,
                    amount: 1,
                    tapped: false,
                },
                None,
            );
        } else {
            let player = seats
                .into_iter()
                .find(|player| recipients & (1 << player.index()) != 0)
                .or_rollback("investigating player");
            self.create_tokens(player, clue, 1, false);
        }
    }

    fn finish_investigation(&mut self, seats: [Player; 2], recipients: u8) {
        let mut first_players = 0;
        for player in seats {
            let bit = 1 << player.index();
            if recipients & bit != 0
                && !std::mem::replace(
                    &mut self.state.players[player.index()].turn_facts.investigated,
                    true,
                )
            {
                first_players |= bit;
            }
        }
        if first_players == 0 {
            return;
        }
        for (source, grant) in
            self.indexed_trigger_sources(self.state.investigate_sources.as_slice())
        {
            if source.zone != Zone::Battlefield
                || first_players & (1 << source.controller.index()) == 0
            {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::FirstInvestigateThisTurn {
                    self.queue_trigger_from(&source, index, grant.map(Box::new));
                }
            }
        }
    }
}
