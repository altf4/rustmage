//! Haste granted by spending particular mana belongs to the exact paid spell.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn staged_haste_payment_updates_the_spell_packet_as_well_as_its_live_keywords() {
    let p = Player::P0;
    let mut game = scenario(p);
    let orb = put(
        &mut game,
        p,
        "Carnelian Orb of Dragonkind",
        Zone::Battlefield,
    );
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    act(
        &mut game,
        Action::ActivateMana {
            card: orb,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    act(&mut game, Action::AnnounceCast { card: dragon });
    pay(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::HASTE));
    assert!(
        game.state
            .stack
            .last()
            .unwrap()
            .source_keywords
            .contains(Keywords::HASTE)
    );
    settle(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::HASTE));
}
