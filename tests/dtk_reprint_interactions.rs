//! Reused Dragons of Tarkir printings exercised through their canonical definitions.
use crate::support::*;
use rustmage_core::{
    cards::{CounterKind, Counters, Keywords},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn inspiring_call_counts_only_its_controllers_creatures_with_plus_one_counters() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let bare = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    for (card, amount) in [(first, 3), (second, 1), (hostile, 2), (artifact, 1)] {
        game.add_counter(card, CounterKind::PlusOne, amount);
    }
    game.add_counter(bare, CounterKind::Stun, 1);
    let call = put(&mut game, P, "Inspiring Call", Zone::Hand);
    cast(&mut game, call, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    for card in [first, second] {
        assert!(game.keywords(card).contains(Keywords::INDESTRUCTIBLE));
    }
    for card in [bare, hostile, artifact] {
        assert!(!game.keywords(card).contains(Keywords::INDESTRUCTIBLE));
    }
    game.finish_cleanup();
    assert!(!game.keywords(first).contains(Keywords::INDESTRUCTIBLE));
    assert!(!game.keywords(second).contains(Keywords::INDESTRUCTIBLE));
}

fn offers_cast(game: &Game, id: CardId) -> bool {
    game.legal_actions().iter().any(|action| {
        matches!(action, Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == id)
    })
}

#[test]
fn dragonlords_servants_stack_generic_reductions_only_for_their_controllers_dragons() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Glorybringer", Zone::Hand);
    let giant = put(&mut game, P, "Hill Giant", Zone::Hand);
    put(&mut game, Q, "Dragonlord's Servant", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 2, 0, 1];
    assert!(!offers_cast(&game, dragon));
    assert!(!offers_cast(&game, giant));

    put(&mut game, P, "Dragonlord's Servant", Zone::Battlefield);
    assert!(!offers_cast(&game, dragon));
    put(&mut game, P, "Dragonlord's Servant", Zone::Battlefield);
    assert!(!offers_cast(&game, giant));

    let mut lacking_red = game.clone();
    lacking_red.state.players[P.index()].mana = [0, 0, 0, 1, 0, 5];
    assert!(!offers_cast(&lacking_red, dragon));

    cast(&mut game, dragon, None);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.cast.unwrap().payment, [0, 0, 0, 2, 0, 1]);
    assert_eq!(spell.mana_value(), 5);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
}

#[test]
fn seismic_rupture_deals_two_to_grounded_creatures_on_both_sides_including_a_new_animation() {
    let mut game = scenario(P);
    let rupture = put(&mut game, P, "Seismic Rupture", Zone::Hand);
    let friendly = put(&mut game, P, "Silvercoat Lion", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Silvercoat Lion", Zone::Battlefield);
    let grounded = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let flying = put(&mut game, Q, "Vampire Nighthawk", Zone::Battlefield);
    let land = put(&mut game, P, "Restless Fortress", Zone::Battlefield);
    let ordinary_land = put(&mut game, Q, "Forest", Zone::Battlefield);
    cast(&mut game, rupture, None);
    let without_animation = game.clone();
    act(
        &mut game,
        Action::Activate {
            card: land,
            ability: 1,
            target: None,
            payment: [1, 0, 1, 0, 0, 2],
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(stats(&game, land), (1, 4));
    settle(&mut game);
    assert_eq!(game.object_view(land).damage, 2);

    let mut without_animation = without_animation;
    settle(&mut without_animation);
    assert_eq!(without_animation.object_view(land).damage, 0);
    for branch in [game, without_animation] {
        for dead in [friendly, opposing] {
            assert_eq!(branch.object_view(dead).zone, Zone::Graveyard);
        }
        assert_eq!(branch.object_view(grounded).damage, 2);
        assert_eq!(branch.object_view(flying).damage, 0);
        assert_eq!(branch.object_view(ordinary_land).damage, 0);
        assert_eq!(branch.state.players[P.index()].life, 20);
        assert_eq!(branch.state.players[Q.index()].life, 20);
    }
}
