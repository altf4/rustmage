//! Auras sharing creature types, damage prevention and reflected mana sources.
use super::permanents::{activate, play, produce};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn sacrificed_crowns_share_the_bonus_across_players_until_cleanup() {
    for (name, bonus, kw) in [
        (
            "Crown of Awe",
            (2, 2),
            Keywords::PROTECTION_BLACK.union(Keywords::PROTECTION_RED),
        ),
        ("Crown of Ascension", (2, 2), Keywords::FLYING),
        ("Crown of Fury", (3, 2), Keywords::FIRST_STRIKE),
        ("Crown of Suspicion", (4, 1), Keywords::NONE),
        ("Crown of Vigor", (3, 3), Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), bonus, "{name}");
        assert_eq!(g.keywords(unit), kw, "{name}");
        assert_eq!(stats(&g, ally), (2, 2));
        assert_eq!(g.keywords(ally), Keywords::NONE);
        activate(&mut g, aura, 0, None);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        for id in [unit, ally, enemy] {
            assert_eq!(stats(&g, id), bonus, "{name}");
            assert_eq!(g.keywords(id), kw, "{name}");
        }
        assert_eq!(stats(&g, other), (3, 3));
        assert_eq!(g.keywords(other), Keywords::NONE);
        let late = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, late), (2, 2));
        assert_eq!(g.keywords(late), Keywords::NONE);
        g.finish_cleanup();
        for id in [unit, ally, enemy] {
            assert_eq!(stats(&g, id), (2, 2));
            assert_eq!(g.keywords(id), Keywords::NONE);
        }
    }
}

#[test]
fn continuous_prevention_checks_the_damage_direction_and_exact_attachment() {
    for name in ["Defang", "Muzzle", "Inviolability"] {
        for combat in [false, true] {
            let mut g = scenario(P);
            let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
            let aura = play(&mut g, name, Some(Target::Card(unit)));
            let outgoing = DamageEvent {
                source: g.damage_source(unit),
                target: Target::Player(P),
                amount: 1,
                combat,
                preventable: true,
            };
            let incoming = DamageEvent {
                source: g.damage_source(other),
                target: Target::Card(unit),
                amount: 1,
                combat,
                preventable: true,
            };
            g.apply_damage_batch(&[outgoing, incoming]);
            g.advance_replacements(true);
            let protects = name == "Inviolability";
            assert_eq!(
                g.state.players[P.index()].life,
                if protects { 19 } else { 20 },
                "{name}"
            );
            assert_eq!(
                g.object_view(unit).damage,
                if protects { 0 } else { 1 },
                "{name}"
            );
            g.move_object(aura, Zone::Exile);
            g.apply_damage_batch(&[outgoing, incoming]);
            g.advance_replacements(true);
            assert_eq!(
                g.state.players[P.index()].life,
                if protects { 18 } else { 19 }
            );
            assert_eq!(g.object_view(unit).damage, if protects { 1 } else { 2 });
        }
    }
}

fn tap_for(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}
#[test]
fn fellwar_stone_checks_only_colors_of_opposing_lands_even_when_tapped() {
    let mut g = scenario(P);
    let stone = play(&mut g, "Fellwar Stone", None);
    put(&mut g, P, "Mountain", Zone::Battlefield);
    put(&mut g, Q, "Wastes", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, tap_for(stone, [0, 0, 0, 1, 0, 0]));
    reject(&mut g, tap_for(stone, [0, 0, 0, 0, 0, 1]));
    let mut none = g.clone();
    produce(&mut none, stone, [0; 6]);
    assert!(none.object_view(stone).tapped);
    assert_eq!(none.state.players[P.index()].mana, [0; 6]);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    let green = [0, 0, 0, 0, 1, 0];
    produce(&mut g, stone, green);
    assert_eq!(g.state.players[P.index()].mana, green);
}

#[test]
fn sphere_observes_commander_identity_and_can_be_sacrificed_while_tapped() {
    let mut none = scenario(P);
    let sphere = play(&mut none, "Commander's Sphere", None);
    none.state.players[P.index()].mana = [0; 6];
    produce(&mut none, sphere, [0; 6]);
    assert_eq!(none.state.players[P.index()].mana, [0; 6]);
    assert!(none.object_view(sphere).tapped);
    activate(&mut none, sphere, 1, None);
    assert_eq!(none.object_view(sphere).zone, Zone::Graveyard);
    assert_eq!(none.state.players[P.index()].cards_drawn_this_turn, 1);

    let commander = Card::from_name("Glissa Sunslayer").unwrap();
    let mut deck = vec![Card::Forest; 8];
    deck[0] = commander;
    let mut g = Game::new_with_commanders(
        Config {
            decks: [deck, vec![Card::Island; 8]],
            seed: 23,
            starting_player: P,
            deck_rules: DeckRules::Freeform,
        },
        [Some(commander), None],
    )
    .unwrap();
    for player in [P, Q] {
        g.apply(player, Action::Keep).unwrap();
    }
    for _ in 0..8 {
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            break;
        }
        let action = if matches!(g.state.pending, Pending::OpeningHand { .. }) {
            Action::FinishOpeningHand
        } else {
            Action::Pass
        };
        act(&mut g, action);
    }
    let card = put(&mut g, P, "Commander's Sphere", Zone::Battlefield);
    for color in 0..6 {
        let mut mana = [0; 6];
        mana[color] = 1;
        if matches!(color, 2 | 4) {
            let mut copy = g.clone();
            produce(&mut copy, card, mana);
            assert_eq!(copy.state.players[P.index()].mana, mana);
        } else {
            reject(&mut g, tap_for(card, mana));
        }
    }
}
