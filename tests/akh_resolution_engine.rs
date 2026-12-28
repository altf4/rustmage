//! Amonkhet resolution-time amounts and public object choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const THRONE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::Opponent,
            AmountValue::ControllerTappedCreatures,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tapped_creature_loss_counts_at_resolution() {
    let player = Player::P0;
    let throne = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(throne, &THRONE)]);
    let mut game = scenario(player);
    spawn(&mut game, player, throne, Zone::Battlefield);
    let ready_in_response = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let stays_tapped = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    for id in [ready_in_response, stays_tapped, opposing, land] {
        game.state.objects[id as usize].tapped = true;
    }
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let untap = put(&mut game, player, "Stony Strength", Zone::Hand);

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(ready_in_response)));
    settle(&mut game);

    assert!(!game.object_view(ready_in_response).tapped);
    assert!(game.object_view(stays_tapped).tapped);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}


const GLYPH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstTargetedByEitherPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelated],
    }],
    ..CardRules::EMPTY
};

#[test]
fn first_targeting_from_either_seat_counters_only_that_stack_item() {
    let player = Player::P0;
    let creature = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &GLYPH)]);
    for first_actor in [player, player.other()] {
        let mut game = scenario(player);
        let glyph = spawn(&mut game, player, creature, Zone::Battlefield);
        let first = put(&mut game, first_actor, "Giant Growth", Zone::Hand);
        let second = put(&mut game, first_actor.other(), "Giant Growth", Zone::Hand);
        if first_actor != player {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, first, Some(Target::Card(glyph)));
        settle(&mut game);
        assert_eq!(game.object_view(glyph).stats.power, 2);
        if game.actor() != Some(first_actor.other()) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, second, Some(Target::Card(glyph)));
        settle(&mut game);
        assert_eq!(game.object_view(glyph).stats.power, 5);
    }
}
