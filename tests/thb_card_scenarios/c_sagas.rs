//! Real chapter progression through the first main phase and sacrifice after the final trigger.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const D: Player = Player::P1;

fn next(g: &mut Game, saga: CardId, chapter: u64) {
    g.state.turn += 1;
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    assert_eq!(g.counter_count(saga, CounterKind::Lore), chapter);
    assert_eq!(g.object_view(saga).zone, Zone::Battlefield);
}
fn pick(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn binding_mills_three_each_counts_only_exiled_creatures_and_recovers_owned_cards() {
    let mut g = scenario(P);
    let own = ["Forest", "Bear Cub", "Shock"].map(|name| put(&mut g, P, name, Zone::Library));
    let other =
        ["Mountain", "Hill Giant", "Grizzly Bears"].map(|name| put(&mut g, D, name, Zone::Library));
    let saga = put(&mut g, P, "The Binding of the Titans", Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 1);
    for id in own.into_iter().chain(other) {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    for player in [P, D] {
        assert_eq!(g.state.players[player.index()].library.len(), 8);
    }
    next(&mut g, saga, 2);
    let mut none = g.clone();
    branch(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(none.state.players[P.index()].life, 20);
    let mut mixed = g.clone();
    act(&mut mixed, pick(own[1]));
    aim(&mut mixed, Target::Card(other[0]));
    settle(&mut mixed);
    assert_eq!(mixed.state.players[P.index()].life, 21);
    assert_eq!(mixed.object_view(other[0]).zone, Zone::Exile);
    assert_eq!(mixed.object_view(own[1]).zone, Zone::Exile);
    branch(&mut g, pick(other[1]));
    reject(&mut g, pick(other[1]));
    aim(&mut g, Target::Card(other[2]));
    let mut stale = g.clone();
    stale.move_object(other[1], Zone::Hand);
    stale.move_object(other[1], Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[P.index()].life, 21);
    assert_eq!(stale.object_view(other[1]).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(other[2]).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    next(&mut g, saga, 3);
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, pick(other[0]));
    reject(&mut g, pick(own[2]));
    for id in [own[0], own[1]] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        assert_eq!(child.object_view(saga).zone, Zone::Battlefield);
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Hand);
        assert_eq!(child.object_view(saga).zone, Zone::Graveyard);
    }
}

#[test]
fn games_power_is_checked_at_resolution_and_the_final_gold_can_be_spent_tapped() {
    let mut g = scenario(P);
    let giant = put(&mut g, D, "Voracious Typhon", Zone::Battlefield);
    let saga = put(&mut g, P, "The First Iroan Games", Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 1);
    let soldier = g.controlled_token_ids(P).next().unwrap();
    let view = g.object_view(soldier);
    assert_eq!(view.card, Card::from_catalogue_id(5241));
    assert_eq!(view.colors, 1);
    assert!(g.has_subtype(soldier, "Human") && g.has_subtype(soldier, "Soldier"));
    assert_eq!(stats(&g, soldier), (1, 1));
    next(&mut g, saga, 2);
    reject(&mut g, pick(giant));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(soldier));
    settle(&mut g);
    assert_eq!(g.counter_count(soldier, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, soldier), (4, 4));
    let mut late = g.clone();
    late.move_object(soldier, Zone::Exile);
    next(&mut late, saga, 3);
    assert_eq!(late.state.stack.len(), 1);
    put(&mut late, P, "Voracious Typhon", Zone::Battlefield);
    settle(&mut late);
    assert_eq!(late.hand_count(P), 2);
    next(&mut g, saga, 3);
    let mut gone = g.clone();
    gone.move_object(soldier, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.hand_count(P), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 2);
    next(&mut g, saga, 4);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    let gold = g.controlled_token_ids(P).find(|&id| id != soldier).unwrap();
    assert_eq!(g.object_view(gold).card, Card::from_catalogue_id(10352));
    assert!(g.has_subtype(gold, "Gold"));
    g.tap_objects_as(P, &[gold]);
    g.state.players[P.index()].mana = [0; 6];
    for color in 0..5 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[color] = 1;
        branch(
            &mut child,
            Action::ActivateMana {
                card: gold,
                ability: 0,
                production,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        assert_eq!(child.state.players[P.index()].mana, production);
        assert_eq!(child.controlled_token_ids(P).count(), 1);
    }
}
