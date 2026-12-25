use crate::support::*;
use rustmage::{
    Action, CardId, Counters, Game, Keywords,
    Player::{P0, P1},
    Target, Zone,
};

#[path = "support/iko.rs"]
mod shared;

const CAULDRON: &str = "Pestilent Cauldron // Restorative Burst";
const PAYMENT: [u32; 6] = [0, 0, 0, 0, 0, 4];

fn activations(card: CardId, ability: u16) -> [Action; 2] {
    [
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
        Action::BeginActivate {
            card,
            ability,
            payment: PAYMENT,
            counter_payment: Counters::default(),
        },
    ]
}

fn unavailable(game: &mut Game, actions: &[Action]) {
    let menu = game.legal_action_space();
    assert!(!menu.manual_actions);
    for action in actions {
        assert!(!menu.choices.contains(action), "{action:?}");
        reject(game, action.clone());
    }
}

#[test]
fn prepaid_tunnel_requires_a_shared_creature_type() {
    let mut game = scenario(P0);
    game.state.players[0].mana = PAYMENT;
    let tunnel = put(&mut game, P0, "Secret Tunnel", Zone::Battlefield);
    let bear = put(&mut game, P0, "Grizzly Bears", Zone::Battlefield);
    let dragon = put(&mut game, P0, "Shivan Dragon", Zone::Battlefield);
    let actions = activations(tunnel, 1);
    unavailable(&mut game, &actions);

    let cub = put(&mut game, P0, "Bear Cub", Zone::Battlefield);
    let [announce, begin] = actions;
    assert!(game.legal_actions().contains(&announce));
    shared::branch(&mut game, begin);
    unavailable(
        &mut game,
        &[Action::ChooseTarget {
            target: Target::Card(dragon),
        }],
    );
    for card in [bear, cub] {
        shared::aim(&mut game, Target::Card(card));
    }
    settle(&mut game);
    for card in [bear, cub] {
        assert!(game.keywords(card).contains(Keywords::CANT_BE_BLOCKED));
    }
}

#[test]
fn prepaid_cauldron_requires_four_cards_in_one_graveyard() {
    let mut game = scenario(P0);
    game.state.players[0].mana = PAYMENT;
    let cauldron = put(&mut game, P0, CAULDRON, Zone::Battlefield);
    let [_, _, first, second] =
        [P0, P0, P1, P1].map(|p| put(&mut game, p, "Forest", Zone::Graveyard));
    let actions = activations(cauldron, 2);
    unavailable(&mut game, &actions);

    let [third, fourth] = [P1, P1].map(|p| put(&mut game, p, "Forest", Zone::Graveyard));
    let [announce, begin] = actions;
    assert!(game.legal_actions().contains(&announce));
    shared::branch(&mut game, begin);
    for card in [first, second, third, fourth] {
        shared::aim(&mut game, Target::Card(card));
    }
    settle(&mut game);
    for card in [first, second, third, fourth] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn cauldron_first_picks_must_leave_enough_cards_in_that_graveyard() {
    for n in [4, 256] {
        let mut game = scenario(P0);
        game.state.players[0].mana = PAYMENT;
        let cauldron = put(&mut game, P0, CAULDRON, Zone::Battlefield);
        let [short, _, _] = [P0; 3].map(|p| put(&mut game, p, "Forest", Zone::Graveyard));
        for _ in 0..n {
            put(&mut game, P1, "Forest", Zone::Graveyard);
        }
        for action in activations(cauldron, 2) {
            let mut branch = game.clone();
            act(&mut branch, action);
            Game::take_target_walks();
            let menu = branch.legal_action_space();
            assert!(!menu.manual_actions);
            assert!(Game::take_target_walks() <= 2, "{n} candidates");
            assert_eq!(
                menu.choices
                    .iter()
                    .filter(|a| matches!(a, Action::ChooseTarget { .. }))
                    .count(),
                n
            );
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(short),
                },
            );
            assert!(Game::take_target_walks() <= 1, "{n} candidates");
        }
    }
}
