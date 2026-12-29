use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WORLD_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: false,
            predicate: EntryPredicate::kinds(2),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

const CAST_OR_ATTACK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_land_triggers_under_either_controller() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Candy Trail").unwrap(), &WORLD_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    for (controller, name, expected_life) in [
        (player, "Forest", 21),
        (player.other(), "Evolving Wilds", 22),
        (player.other(), "Grizzly Bears", 22),
    ] {
        let object = put(&mut game, controller, name, Zone::Hand);
        game.move_object(object, Zone::Battlefield);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, expected_life);
    }
}

#[test]
fn same_ability_triggers_on_cast_and_attack_but_not_on_entry() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CAST_OR_ATTACK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let cast_card = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, cast_card, None);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    game.move_object(attacker, Zone::Battlefield);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    game.state.objects[attacker as usize].summoning_sick = false;
    for _ in 0..4 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}
