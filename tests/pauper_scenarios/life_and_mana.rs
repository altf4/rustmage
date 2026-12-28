use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::combat_spells::{play, resolve_scry};

#[test]
fn life_and_draw_amounts_are_independent() {
    for (name, gain, draw) in [
        ("Angel's Mercy", 7, 0),
        ("Chaplain's Blessing", 5, 0),
        ("Dosan's Oldest Chant", 6, 1),
        ("Nourish", 6, 0),
        ("Resupply", 6, 1),
        ("Ritual of Rejuvenation", 4, 1),
        ("Sacred Nectar", 4, 0),
        ("Spring of Eternal Peace", 8, 0),
        ("Whitesun's Passage", 5, 0),
        ("Meditation Puzzle", 8, 0),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].life, 20 + gain, "{name}");
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            draw,
            "{name}"
        );
        assert_eq!(g.state.players[P.other().index()].life, 20);
    }
}

#[test]
fn burn_damage_and_bonus_effects_resolve() {
    for (name, amount, heal, draw, scry, player) in [
        ("Gut Shot", 1, 0, 0, 0, true),
        ("Breath of Fire", 2, 0, 0, 0, false),
        ("Burn Trail", 3, 0, 0, 0, true),
        ("Cinder Storm", 7, 0, 0, 0, true),
        ("Covenant of Blood", 4, 4, 0, 0, true),
        ("Ember Shot", 3, 0, 1, 0, true),
        ("Explosive Impact", 5, 0, 0, 0, true),
        ("Ghostfire", 3, 0, 0, 0, true),
        ("Hornet Sting", 1, 0, 0, 0, true),
        ("Magma Jet", 2, 0, 0, 2, true),
        ("Scorching Spear", 1, 0, 0, 0, true),
        ("Spark Jolt", 1, 0, 0, 1, true),
        ("Magmatic Sinkhole", 5, 0, 0, 0, false),
        ("Leaf Arrow", 3, 0, 0, 0, false),
        ("Lava Spike", 3, 0, 0, 0, true),
        ("Burning Fields", 5, 0, 0, 0, true),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let victim = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
        if name == "Ghostfire" {
            assert_eq!(g.object_view(card).colors, 0);
        }
        play(
            &mut g,
            card,
            if player {
                Target::Player(P.other())
            } else {
                Target::Card(victim)
            },
        );
        resolve_scry(&mut g, scry);
        if player {
            assert_eq!(
                g.state.players[P.other().index()].life,
                20 - amount,
                "{name}"
            );
        } else if amount >= 5 {
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard, "{name}");
        } else {
            assert_eq!(g.object_view(victim).damage, amount, "{name}");
        }
        assert_eq!(g.state.players[P.index()].life, 20 + heal, "{name}");
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            draw,
            "{name}"
        );
    }
}

#[test]
fn rituals_add_the_full_printed_amount_after_payment() {
    for (name, payment, mana) in [
        ("Dark Ritual", [0, 0, 1, 0, 0, 0], [0, 0, 3, 0, 0, 0]),
        ("Seething Song", [0, 0, 0, 1, 0, 2], [0, 0, 0, 5, 0, 0]),
        ("Pyretic Ritual", [0, 0, 0, 1, 0, 1], [0, 0, 0, 3, 0, 0]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        g.state.players[P.index()].mana = payment;
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].mana, mana, "{name}");
    }
}
#[test]
fn prepared_names_have_independent_physical_spells() {
    for (name, alias) in [
        ("Brainstorm", "@prepare/harmonized_trio_brainstorm"),
        ("Careful Study", "@prepare/spellbook_seeker_careful_study"),
        ("Stream of Life", "@prepare/infirmary_healer_stream_of_life"),
        (
            "Rampant Growth",
            "@prepare/studious_first_year_rampant_growth",
        ),
        ("Jump", "@prepare/encouraging_aviator_jump"),
        ("Seething Song", "@prepare/blazing_firesinger_seething_song"),
    ] {
        let physical = Card::from_name(name).unwrap();
        let copy = Card::from_name(alias).unwrap();
        assert_ne!(physical, copy);
        assert_eq!(copy.identity(), alias);
        assert_eq!(physical.identity(), name);
        assert!(!physical.is_prepared_face() && copy.is_prepared_face());
        assert_eq!(physical.effect(), copy.effect(), "{name}");
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Stream of Life", Zone::Hand);
    crate::flows::cast_x(&mut g, card, 4, &[Target::Player(P.other())]);
    settle(&mut g);
    assert_eq!(g.state.players[P.other().index()].life, 24);
    let ramp = put(&mut g, P, "Rampant Growth", Zone::Hand);
    let land = put(&mut g, P, "Island", Zone::Library);
    cast(&mut g, ramp, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::ChooseSearch { card: land });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(land) && g.object_view(land).tapped);
}

#[test]
fn delve_creatures_pay_the_colored_symbol_and_exile_exact_fuel() {
    for (name, generic, color, size, keywords) in [
        ("Gurmag Angler", 6, 2, (5, 5), Keywords::NONE),
        ("Sultai Scavenger", 5, 2, (3, 3), Keywords::FLYING),
        ("Hooting Mandrills", 5, 4, (4, 4), Keywords::TRAMPLE),
        ("Shambling Attendants", 7, 2, (3, 5), Keywords::DEATHTOUCH),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let donors: Vec<_> = (0..generic)
            .map(|_| put(&mut g, P, "Forest", Zone::Graveyard))
            .collect();
        g.state.players[P.index()].mana = [0; 6];
        reject(&mut g, Action::AnnounceCast { card });
        g.state.players[P.index()].mana[color] = 1;
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::BeginDelve);
        act(&mut g, Action::ChooseCastCost { clause: 0 });
        for &id in &donors {
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseDelver { object });
        }
        pay(&mut g);
        settle(&mut g);
        assert!(
            donors
                .iter()
                .all(|&id| g.object_view(id).zone == Zone::Exile)
        );
        assert_eq!(stats(&g, card), size, "{name}");
        assert_eq!(g.keywords(card), keywords, "{name}");
    }
}
