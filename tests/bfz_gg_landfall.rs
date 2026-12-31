//! Green and multicolor landfall and land animation.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn omnath_creates_red_green_elementals_and_two_deaths_deal_three_each() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let omnath = put(&mut game, player, "Omnath, Locus of Rage", Zone::Hand);
    cast(&mut game, omnath, None);
    settle(&mut game);
    assert_eq!(stats(&game, omnath), (5, 5));

    let land = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let elemental = tokens[0];
    assert_eq!(stats(&game, elemental), (5, 5));
    let token = game.object_view(elemental);
    assert_eq!(token.card, Card::from_catalogue_id(18694));
    assert_eq!(token.colors, colors::RED | colors::GREEN);
    assert!(token.has_subtype("Elemental"));

    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, enemy, "Creeping Trailblazer", Zone::Battlefield);
    let wrath = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, wrath, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for recipient in [player, enemy] {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(recipient),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
    }
    assert_eq!(game.object_view(omnath).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(elemental));
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
    assert_eq!(game.state.players[enemy.index()].life, 17);
}
