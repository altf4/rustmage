//! Temporary type changes and starting conditions on activated abilities.
use crate::flows::{advance, apply_raw_and_index};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId, ability: u16, target: Option<CardId>, payment: Mana) -> Action {
    Action::Activate {
        card,
        ability,
        counter_payment: Counters::default(),
        target: target.map(Target::Card),
        payment,
    }
}

#[test]
fn fixed_land_types_replace_intrinsic_mana_until_cleanup() {
    for land_name in ["Mountain", "Sacred Foundry", "Elegant Parlor"] {
        for (name, kind, color) in [
            ("Kavu Recluse", "Forest", 4),
            ("Slimy Kavu", "Swamp", 2),
            ("Tidal Warrior", "Island", 1),
        ] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Battlefield);
            let land = put(&mut g, P, land_name, Zone::Battlefield);
            let other = put(&mut g, Q, "Mountain", Zone::Battlefield);
            let ability = |id| activate(card, 0, Some(id), [0; 6]);
            reject(&mut g, ability(card));
            let mut foreign = g.clone();
            apply_raw_and_index(&mut foreign, ability(other));
            settle(&mut foreign);
            assert!(foreign.has_subtype(other, kind));
            apply_raw_and_index(&mut g, ability(land));
            settle(&mut g);
            assert!(g.object_view(card).tapped);
            assert!(g.has_subtype(land, kind) && !g.has_subtype(land, "Mountain"));
            assert!(!g.has_subtype(other, kind));
            assert!(!g.has_subtype(land, "Plains"));
            let grantor = g.object_ref(land);
            reject(
                &mut g,
                Action::TapGrantedMana {
                    card: land,
                    grantor,
                    production: [0, 0, 0, 1, 0, 0],
                },
            );
            g.state.players[0].mana = [0; 6];
            let mut production = [0; 6];
            production[color] = 1;
            let mana = Action::TapGrantedMana {
                card: land,
                grantor: g.object_ref(land),
                production,
            };
            apply_raw_and_index(&mut g, mana);
            assert_eq!(g.state.players[0].mana, production);
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert!(g.has_subtype(land, "Mountain") && !g.has_subtype(land, kind));
            assert_eq!(g.has_subtype(land, "Plains"), land_name != "Mountain");
        }
    }
}

#[test]
fn a_later_type_change_takes_precedence_until_cleanup() {
    let mut g = scenario(P);
    let giver = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
    let remover = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
    let cub = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let all = |g: &Game, id| {
        let obj = g.object_view(id);
        CREATURE_TYPES.iter().all(|name| obj.has_subtype(name))
    };
    let none = |g: &Game, id| {
        let obj = g.object_view(id);
        CREATURE_TYPES.iter().all(|name| !obj.has_subtype(name))
    };
    assert!(all(&g, giver));
    let mut blanked = g.clone();
    apply_raw_and_index(&mut blanked, activate(remover, 1, Some(giver), [0; 6]));
    settle(&mut blanked);
    assert!(none(&blanked, giver));
    assert_eq!(blanked.keywords(giver), Keywords::CHANGELING);
    blanked.begin_step(Step::Cleanup);
    blanked.finish_cleanup();
    assert!(all(&blanked, giver));

    apply_raw_and_index(&mut g, activate(giver, 0, Some(cub), [0; 6]));
    settle(&mut g);
    assert!(all(&g, cub));
    apply_raw_and_index(&mut g, activate(remover, 1, Some(cub), [0; 6]));
    settle(&mut g);
    assert!(none(&g, cub));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(g.has_subtype(cub, "Bear") && !g.has_subtype(cub, "Angel"));
}

#[test]
fn formidable_checks_total_power_only_when_starting_an_activation() {
    for (name, payment) in [
        ("Atarka Beastbreaker", [0, 0, 0, 0, 1, 4]),
        ("Glade Watcher", [0, 0, 0, 0, 1, 0]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        if name == "Atarka Beastbreaker" {
            put(&mut g, P, "Goblin Piker", Zone::Battlefield);
        } else {
            put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
            let mut denied = g.clone();
            advance(&mut denied, |g| g.state.pending == Pending::Attackers);
            reject(&mut denied, Action::Attack { card });
        }
        put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        g.state.players[0].mana = payment;
        let action = activate(card, 0, None, payment);
        reject(&mut g, action.clone());
        let extra = put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
        apply_raw_and_index(&mut g, action.clone());
        g.move_object(giant, Zone::Graveyard);
        g.move_object(extra, Zone::Graveyard);
        settle(&mut g);
        if name == "Atarka Beastbreaker" {
            assert_eq!(stats(&g, card), (6, 6));
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, card), (2, 2));
        } else {
            assert!(g.keywords(card).contains(Keywords::DEFENDER));
            advance(&mut g, |g| g.state.pending == Pending::Attackers);
            apply_raw_and_index(&mut g, Action::Attack { card });
        }
    }
}

#[test]
fn the_prowler_requires_a_completed_discard_and_charges_life_before_the_draw() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Gilt-Blade Prowler", Zone::Battlefield);
    let looter = put(&mut g, P, "Merfolk Looter", Zone::Battlefield);
    let spare = put(&mut g, P, "Island", Zone::Hand);
    let payment = [0, 0, 0, 0, 0, 1];
    g.state.players[0].mana = payment;
    let action = activate(source, 0, None, payment);
    reject(&mut g, action.clone());
    apply_raw_and_index(&mut g, activate(looter, 0, None, [0; 6]));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Discard { card: spare });
    settle(&mut g);
    apply_raw_and_index(&mut g, action);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.hand_count(P), 1);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 2);
}
