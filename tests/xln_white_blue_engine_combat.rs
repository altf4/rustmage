use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER_COHORT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(Keywords::NONE),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    for _ in 0..2 {
        act(game, Action::Pass);
    }
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn repeated_delayed_combat_cohorts_share_one_damage_batch_walk() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &PLAYER_COHORT)]);
    let actor = Player::P0;
    for width in [8, 32] {
        let mut game = scenario(actor);
        game.state.players[actor.index()].mana = [64; 6];
        game.state.players[actor.other().index()].life = 160;
        for _ in 0..width {
            let spell = spawn(&mut game, actor, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
        }
        let attackers: Vec<_> = (0..width)
            .map(|_| put(&mut game, actor, "Grizzly Bears", Zone::Battlefield))
            .collect();
        Game::take_combat_cohort_damage_rows();
        declare(&mut game, &attackers);
        let expected_life = 20 + width as i128;
        for _ in 0..(4 * width + 16) {
            if game.state.players[actor.index()].life == expected_life {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
                )
            });
        }
        assert_eq!(game.state.players[actor.index()].life, expected_life);
        assert_eq!(
            game.state.players[actor.other().index()].life,
            160 - 2 * width as i128
        );
        assert_eq!(Game::take_combat_cohort_damage_rows(), width);
    }
}
