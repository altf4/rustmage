//! Solphim’s damage replacement and exact two-card activation cost.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn solphim_doubles_damage_against_the_opponent_and_pays_two_distinct_discards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let solphim = spawn(
        &mut game,
        player,
        Card::from_name("Solphim, Mayhem Dominus").unwrap(),
        Zone::Battlefield,
    );
    let own = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let mut compare = game.clone();
    cast(&mut compare, shock, Some(Target::Card(own)));
    settle(&mut compare);
    assert_eq!(compare.object_view(own).damage, 2);
    cast(&mut game, shock, Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);

    let first = put(&mut game, player, "Mountain", Zone::Hand);
    let second = put(&mut game, player, "Forest", Zone::Hand);
    let retained = put(&mut game, player, "Shock", Zone::Hand);
    let payment = [0, 0, 0, 1, 0, 1];
    game.state.players[player.index()].mana = payment;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: solphim,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let cost = game
        .observe(player)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::PhyrexianLife))
        .unwrap()
        .index;
    act(&mut game, Action::ChooseActivationCost { cost });
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(retained).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 18);
    settle(&mut game);
    assert_eq!(game.counter_count(solphim, CounterKind::Indestructible), 1);
}
