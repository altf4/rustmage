//! A creature's own entry from its controller's graveyard and a turn-qualified batch departure.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
const ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersFromYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(2),
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: None,
            },
            Instruction::draw(3),
        ],
    }],
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::CardsLeaveGraveyard(1 | 16),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn entry_from_own_graveyard_can_discard_an_empty_hand_and_draw_but_foreign_graveyards_do_not_trigger()
 {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &ENTRANT)]);
    for owner in [Player::P0, Player::P1] {
        for controller in [owner, owner.other()] {
            let mut g = scenario(owner);
            let card = put(&mut g, owner, "Grizzly Bears", Zone::Graveyard);
            let mut movement = g.entry_move(card, Zone::Battlefield, false);
            movement.controller = controller;
            g.stage_entries(vec![movement], None);
            g.prepare_triggers();
            assert_eq!(g.state.stack.len(), usize::from(controller == owner));
            if controller == owner {
                act(&mut g, Action::Pass);
                act(&mut g, Action::Pass);
                let mut declined = g.clone();
                act(&mut declined, Action::ChooseOptional { accept: false });
                settle(&mut declined);
                assert_eq!(declined.hand_count(owner), 0);
                act(&mut g, Action::ChooseOptional { accept: true });
                settle(&mut g);
                assert_eq!(g.hand_count(owner), 3);
                assert_eq!(g.state.players[owner.index()].cards_discarded_this_turn, 0);
            }
        }
    }
}
#[test]
fn a_simultaneous_artifact_and_creature_departure_triggers_only_once_on_the_observers_turn() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let player = Player::P0;
    for active in [player, player.other()] {
        let mut g = scenario(active);
        put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, player, "Short Bow", Zone::Graveyard);
        let creature = put(&mut g, player, "Grizzly Bears", Zone::Graveyard);
        let moves = [artifact, creature].map(|id| g.entry_move(id, Zone::Hand, false));
        g.stage_entries(moves.to_vec(), None);
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), usize::from(active == player));
        settle(&mut g);
        assert_eq!(
            g.state.players[player.index()].life,
            if active == player { 21 } else { 20 }
        );
    }
}
