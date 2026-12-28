//! Amonkhet combat declarations, restrictions, and exact histories.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CELEBRANT: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::UntapCreatures(CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_to_attackers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        if game.legal_actions().contains(&Action::FinishBlockers) {
            act(game, Action::FinishBlockers);
        } else {
            act(game, Action::Pass);
        }
    }
    assert_eq!(game.state.pending, Pending::Attackers);
}

#[test]
fn committed_attack_exert_is_ineligible_during_the_additional_combat() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CELEBRANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let celebrant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let untap = put(&mut game, player, "Stony Strength", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::AttackExert { player });
    let before = game.snapshot();
    let pay_exert = Action::ChooseAttackExert { exert: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &pay_exert)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, pay_exert);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert!(game.object_view(celebrant).tapped);
    assert!(!game.object_view(other).tapped);
    assert_eq!(game.observe(player).exertions.unwrap().len(), 1);

    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == forest),
    );
    cast(&mut game, untap, Some(Target::Card(celebrant)));
    settle(&mut game);
    assert!(!game.object_view(celebrant).tapped);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::FinishAttackers);
    assert_ne!(game.state.pending, Pending::AttackExert { player });
    assert!(game.object_view(celebrant).tapped);
    assert_eq!(game.observe(player).exertions.unwrap().len(), 1);

    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseAttackExert { exert: false });
    assert!(game.observe(player).exertions.is_none());
    assert!(game.state.stack.is_empty());
}
