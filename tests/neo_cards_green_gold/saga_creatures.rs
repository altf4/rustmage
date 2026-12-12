use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn teachings_mills_then_creates_a_colorless_spirit_and_jugan_creates_a_green_monk() {
    for (name, token, milled) in [
        (
            "Teachings of the Kirin // Kirin-Touched Orochi",
            Card(7492),
            3,
        ),
        (
            "Jugan Defends the Temple // Remnant of the Rising Star",
            Card(7500),
            0,
        ),
    ] {
        let p = Player::P1;
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.counter_count(card, CounterKind::Lore), 1);
        assert_eq!(
            game.state
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard && o.owner == p)
                .count(),
            milled
        );
        assert_eq!(
            game.state
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield && o.controller == p && o.card == token)
                .count(),
            1
        );
    }
}

#[test]
fn heir_enters_modified_only_when_its_controller_already_has_a_modified_creature() {
    for modified in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let source = put(
            &mut g,
            if modified { p } else { p.other() },
            "Fang of Shigeki",
            Zone::Battlefield,
        );
        g.add_counter(source, CounterKind::Shield, 1);
        let heir = put(&mut g, p, "Heir of the Ancient Fang", Zone::Hand);
        cast(&mut g, heir, None);
        settle(&mut g);
        assert_eq!(
            g.counter_count(heir, CounterKind::PlusOne),
            u64::from(modified)
        );
    }
}

#[test]
fn branch_size_tracks_lands_and_the_five_color_dragon_has_its_printed_characteristics() {
    let p = Player::P1;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p, "Mountain", Zone::Battlefield);
    put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let branch = put(&mut g, p, "Branch of Boseiju", Zone::Battlefield);
    assert_eq!(
        g.stats(branch),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    g.move_object(first, Zone::Hand);
    assert_eq!(
        g.stats(branch),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    let dragon = Card::from_name("O-Kagachi Made Manifest").unwrap();
    assert_eq!(dragon.colors(), 31);
}
