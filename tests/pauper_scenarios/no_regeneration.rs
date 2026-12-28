//! Pauper destruction spells, protected targets, and alternative uses.
use super::bonus_spells::kicker;
use super::permanents::{activate, play};
use crate::flows::{announce_activation, choose_targets, spree, tokens};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn seal_expunge_and_feast_or_famine_enforce_their_target_exclusions() {
    for name in ["Seal of Doom", "Expunge", "Feast or Famine"] {
        let mut g = scenario(P);
        let black = put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
        let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        let legal = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let seal = name == "Seal of Doom";
        let id = if seal {
            let id = play(&mut g, name, None);
            announce_activation(&mut g, id, 0);
            id
        } else {
            let id = put(&mut g, P, name, Zone::Hand);
            let mut other = g.clone();
            if name == "Expunge" {
                other.state.players[0].mana = [0, 0, 0, 0, 0, 2];
                activate(&mut other, id, 0, None);
                assert_eq!(other.object_view(id).zone, Zone::Graveyard);
                assert_eq!(other.state.players[0].cards_drawn_this_turn, 1);
                assert_eq!(other.state.players[0].mana, [0; 6]);
                act(&mut g, Action::AnnounceCast { card: id });
            } else {
                spree(&mut other, id, 0, &[]);
                settle(&mut other);
                let zombie = tokens(&other, P, Card::from_catalogue_id(5258));
                assert_eq!(zombie.len(), 1);
                assert_eq!(stats(&other, zombie[0]), (2, 2));
                assert_eq!(other.object_view(zombie[0]).colors, 4);
                assert!(other.has_subtype(zombie[0], "Zombie"));
                act(&mut g, Action::AnnounceCast { card: id });
                act(&mut g, Action::ChooseMode { mode: 1 });
            }
            assert!(other.on_battlefield(legal));
            id
        };
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(black),
            },
        );
        if !seal {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(artifact),
                },
            );
        }
        let victim = if seal { artifact } else { legal };
        choose_targets(&mut g, &[Target::Card(victim)]);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        if seal {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert!(g.on_battlefield(black));
    }
}
#[test]
fn a_kicked_demise_remembers_power_and_controller_even_after_destruction() {
    for indestructible in [false, true] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let victim = put(
                &mut g,
                Q,
                if indestructible {
                    "Brash Taunter"
                } else {
                    "Hill Giant"
                },
                Zone::Battlefield,
            );
            g.add_counter(victim, CounterKind::PlusOne, 1);
            let power = stats(&g, victim).0;
            kicker(
                &mut g,
                "Agonizing Demise",
                paid,
                &[Target::Card(victim)],
                &[],
            );
            settle(&mut g);
            assert_eq!(g.on_battlefield(victim), indestructible);
            assert_eq!(g.state.players[0].life, 20);
            assert_eq!(g.state.players[1].life, if paid { 20 - power } else { 20 });
        }
    }
}
#[test]
fn molder_checks_exact_mana_value_and_gains_life_even_for_indestructible() {
    for name in ["Manalith", "Darksteel Ingot", "Goblin War Drums"] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, name, Zone::Battlefield);
        let small = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        let other = put(&mut g, Q, "Vampire Nighthawk", Zone::Battlefield);
        let spell = put(&mut g, P, "Molder", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseX { value: 3 });
        for id in [small, other] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(unit)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.on_battlefield(unit), name == "Darksteel Ingot");
        assert_eq!(g.state.players[0].life, 23);
    }
}
