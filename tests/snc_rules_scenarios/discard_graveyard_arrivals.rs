//! Discard triggers retain the new graveyard incarnations for their own event.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const COLLECTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileGraveyardArrival {
                from: TriggerObject::Event,
                result: ArrivalExile::Link,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    ..CardRules::EMPTY
};

fn trigger_for_count(game: &Game, amount: u32) -> Action {
    let id = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| {
            item.discard_event
                .is_some_and(|event| event.amount == amount)
        })
        .unwrap()
        .id;
    Action::PutTrigger { id }
}

fn finish_ordering(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn differently_ordered_discard_triggers_exile_only_their_actual_exact_graveyard_arrivals() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COLLECTOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, player, "Opt", Zone::Hand);
    let second = put(&mut game, player, "Shock", Zone::Hand);
    let third = put(&mut game, player, "Mountain", Zone::Hand);
    let fourth = put(&mut game, player, "Island", Zone::Graveyard);

    let from_hand = game.object_ref(first);
    game.discard_batch(&[first, second], None);
    game.discard_batch(&[third], None);
    assert_ne!(game.object_ref(first), from_hand);
    game.prepare_triggers();
    let saved = game.snapshot();
    let mut indexed = scenario(player);
    indexed.restore(&saved).unwrap();

    let place_pair = trigger_for_count(&game, 2);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == place_pair)
        .unwrap();
    let mut other_order = game.clone();
    let place_single = trigger_for_count(&other_order, 1);
    act(&mut other_order, place_single);
    finish_ordering(&mut other_order);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, place_pair);
    assert_eq!(game.snapshot(), indexed.snapshot());
    finish_ordering(&mut game);
    assert_ne!(
        game.state.stack.last().unwrap().id,
        other_order.state.stack.last().unwrap().id
    );

    let old_arrival = game.object_ref(second);
    for game in [&mut game, &mut other_order] {
        game.move_object(second, Zone::Hand);
        game.move_object(second, Zone::Graveyard);
        assert_ne!(game.object_ref(second), old_arrival);
        settle(game);
        for exiled in [first, third] {
            assert_eq!(game.object_view(exiled).zone, Zone::Exile);
        }
        for unlinked in [second, fourth] {
            assert_eq!(game.object_view(unlinked).zone, Zone::Graveyard);
        }
        game.move_object(source, Zone::Graveyard);
        game.prepare_triggers();
        settle(game);
        for returned in [first, third] {
            assert_eq!(game.object_view(returned).zone, Zone::Hand);
        }
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    }
}

#[test]
fn a_discard_replaced_by_exile_never_enters_the_collectors_link() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COLLECTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let replacement = put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let discarded = put(&mut game, player, "Opt", Zone::Hand);
    game.discard_batch(&[discarded], None);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Exile);
    game.move_object(replacement, Zone::Hand);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Exile);
}
