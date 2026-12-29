//! A phased permanent remembers modes already chosen for this incarnation.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Draw a card.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(1)],
                },
                SpellMode {
                    text: "You gain 2 life.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::gain_life(2)],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn phase_in_retains_chosen_modes_until_the_permanent_changes_incarnation() {
    let definition = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(definition, &RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = spawn(&mut game, player, definition, Zone::Battlefield);
    let chosen = Action::ChooseMode { mode: 0 };
    let unused = Action::ChooseMode { mode: 1 };
    end_step(&mut game);
    act(&mut game, chosen.clone());
    settle(&mut game);

    let exact = game.object_ref(creature);
    game.phase_out_batch(&[creature]);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    act(&mut game, Action::Pass);

    let mut returned = game.clone();
    returned.phase_in_for_untap(player);
    assert_eq!(returned.object_ref(creature), exact);
    assert_eq!(returned.object_view(creature).zone, Zone::Battlefield);
    end_step(&mut returned);
    reject(&mut returned, chosen.clone());
    assert!(returned.legal_actions().contains(&unused));
    act(&mut returned, unused);
    settle(&mut returned);
    assert_eq!(returned.state.players[player.index()].life, 22);

    game.phase_in_for_untap(player);
    game.move_object(creature, Zone::Exile);
    game.move_object(creature, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), exact);
    end_step(&mut game);
    assert!(game.legal_actions().contains(&chosen));
}
