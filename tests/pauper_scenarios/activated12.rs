//! Abilities that depend on the exact source zone at the time of an event.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;

#[test]
fn eidolons_trigger_only_in_the_graveyard_on_multicolored_spells() {
    for (name, mana) in [
        ("Enigma Eidolon", [0, 1, 0, 0, 0, 0]),
        ("Entropic Eidolon", [0, 0, 1, 0, 0, 0]),
        ("Sandstorm Eidolon", [0, 0, 0, 1, 0, 0]),
        ("Verdant Eidolon", [0, 0, 0, 0, 1, 0]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let multicolor = put(&mut g, P, "Selesnya Evangel", Zone::Hand);
        let mut live = g.clone();
        cast(&mut live, multicolor, None);
        assert_eq!(live.state.stack.len(), 1);
        settle(&mut live);
        if name == "Verdant Eidolon" {
            let generated = |production| Action::ActivateMana {
                card,
                ability: 0,
                production,
                payment: mana,
                counter_payment: Counters::default(),
            };
            g.state.players[0].mana = mana;
            reject(&mut g, generated([1, 1, 1, 0, 0, 0]));
            for i in 0..5 {
                let mut branch = g.clone();
                let mut output = [0; 6];
                output[i] = 3;
                apply_raw_and_index(&mut branch, generated(output));
                assert!(branch.state.stack.is_empty());
                assert_eq!(branch.state.players[0].mana, output);
                assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
            }
            act(&mut g, generated([0, 0, 0, 0, 3, 0]));
        } else {
            let size = g.state.players[1].library.len();
            exact_cost(&mut g, mana, activate(card, 0));
            choose_targets(
                &mut g,
                &[if name == "Sandstorm Eidolon" {
                    Target::Card(blocker)
                } else {
                    Target::Player(Q)
                }],
            );
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
            settle(&mut g);
            match name {
                "Enigma Eidolon" => assert_eq!(g.state.players[1].library.len(), size - 3),
                "Entropic Eidolon" => {
                    assert_eq!(g.state.players[1].life, 19);
                    assert_eq!(g.state.players[0].life, 21);
                }
                _ => {
                    let mut combat = g.clone();
                    attack(&mut combat, attacker);
                    advance(&mut combat, |g| g.state.pending == Pending::Blockers);
                    reject(&mut combat, Action::Block { attacker, blocker });
                }
            }
        }
        g.state.players[0].mana = [8; 6];
        let mono = put(&mut g, P, "Bear Cub", Zone::Hand);
        cast(&mut g, mono, None);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        cast(&mut g, multicolor, None);
        assert_eq!(g.state.stack.len(), 2, "{name}");
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for accept in [true, false] {
            let mut branch = g.clone();
            apply_raw_and_index(&mut branch, Action::ChooseOptional { accept });
            settle(&mut branch);
            assert_eq!(
                branch.object_view(card).zone,
                if accept { Zone::Hand } else { Zone::Graveyard }
            );
        }
    }
}

#[test]
fn frostwielder_exiles_only_creatures_it_damaged_while_it_remains() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Frostwielder", Zone::Battlefield);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    apply_raw_and_index(&mut g, activate(card, 0));
    choose_targets(&mut g, &[Target::Card(victim)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 1);
    assert!(g.object_view(card).tapped);
    for (target, remove, zone) in [
        (victim, false, Zone::Exile),
        (other, false, Zone::Graveyard),
        (victim, true, Zone::Graveyard),
    ] {
        let mut branch = g.clone();
        if remove {
            branch.move_object(card, Zone::Hand);
        }
        let spell = put(&mut branch, P, "Shock", Zone::Hand);
        cast(&mut branch, spell, Some(Target::Card(target)));
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, zone);
    }
}
