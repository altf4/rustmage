//! Mana and draw timing for a sacrificed filter.
use super::permanents::{play, pool};
use crate::flows::{announce_activation, apply_raw_and_index, checkpoint};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
#[test]
fn a_library_moving_ability_uses_the_stack_and_draws_after_choosing_mana() {
    let mut g = scenario(P);
    let card = play(&mut g, "Chromatic Sphere", None);
    g.state.players[0].mana = pool("C");
    reject(
        &mut g,
        Action::AnnounceMana {
            card,
            ability: 0,
            counter_payment: Counters::default(),
            production: pool("W"),
        },
    );
    announce_activation(&mut g, card, 0);
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let chosen = Action::ChooseMana {
        production: pool("W"),
    };
    checkpoint(&mut g, chosen.clone());
    reject(
        &mut g,
        Action::ChooseMana {
            production: pool("C"),
        },
    );
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    apply_raw_and_index(&mut g, chosen);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[0].mana, pool("W"));
}
