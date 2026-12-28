//! Exact public history before and after graveyard arrivals.
use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

fn graveyard_arrivals(game: &Game, player: Player) -> u64 {
    serde_json::to_value(game.observe(player)).unwrap()["players"][player.index()]
        ["cards_entered_graveyard_this_turn"]
        .as_u64()
        .unwrap_or(0)
}

#[test]
fn public_graveyard_arrivals_include_spell_and_creature_and_repeat_for_one_card() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bear = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let earlier = put(&mut game, player, "Opt", Zone::Graveyard);
    assert_eq!(graveyard_arrivals(&game, player), 0);
    cast(&mut game, shock, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(graveyard_arrivals(&game, player), 1);
    assert_eq!(graveyard_arrivals(&game, opponent), 1);
    for _ in 0..2 {
        game.move_object(earlier, Zone::Hand);
        game.move_object(earlier, Zone::Graveyard);
    }
    assert_eq!(graveyard_arrivals(&game, player), 3);
    assert_eq!(graveyard_arrivals(&game, opponent), 1);
}
