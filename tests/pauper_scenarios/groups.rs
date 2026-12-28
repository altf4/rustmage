use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{advance, apply_raw_and_index, attack};
const Q: Player = Player::P1;

#[test]
fn battlefield_groups_use_current_characteristics_and_ignore_hexproof() {
    for name in [
        "Holy Light",
        "Festergloom",
        "Stench of Decay",
        "Lifecrafter's Gift",
        "Sanctified Charge",
        "Riptide",
        "Toil to Renown",
    ] {
        let mut g = scenario(P);
        let me = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let white = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        let black = put(&mut g, Q, "Sengir Vampire", Zone::Battlefield);
        let metal = put(&mut g, P, "Myr Enforcer", Zone::Battlefield);
        let blue = put(&mut g, Q, "Benthic Giant", Zone::Battlefield);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        if name == "Toil to Renown" {
            for id in [metal, land, me, black] {
                g.state.objects[id as usize].tapped = true;
            }
        }
        if name == "Lifecrafter's Gift" {
            for id in [white, black] {
                g.state.objects[id as usize].counters.plus_one = 1;
            }
        }
        cast(
            &mut g,
            spell,
            (name == "Lifecrafter's Gift").then_some(Target::Card(me)),
        );
        settle(&mut g);
        match name {
            "Lifecrafter's Gift" => {
                assert_eq!(g.counter_count(me, CounterKind::PlusOne), 2);
                assert_eq!(g.counter_count(white, CounterKind::PlusOne), 2);
                assert_eq!(g.counter_count(black, CounterKind::PlusOne), 1);
                assert_eq!(g.counter_count(metal, CounterKind::PlusOne), 0);
            }
            "Sanctified Charge" => {
                assert_eq!(stats(&g, me), (5, 4));
                assert_eq!(stats(&g, white), (6, 5));
                assert_eq!(stats(&g, black), (4, 4));
                assert!(g.keywords(white).contains(Keywords::FIRST_STRIKE));
                assert!(!g.keywords(me).contains(Keywords::FIRST_STRIKE));
            }
            "Riptide" => {
                assert!(g.object_view(blue).tapped);
                assert!(!g.object_view(me).tapped);
            }
            "Toil to Renown" => assert_eq!(g.state.players[0].life, 23),
            _ => {
                assert_eq!(stats(&g, me), (2, 2));
                assert_eq!(stats(&g, blue), (3, 4));
                for (id, avoid) in [
                    (metal, "Stench of Decay"),
                    (white, "Holy Light"),
                    (black, "Festergloom"),
                ] {
                    assert_eq!(
                        stats(&g, id),
                        if name == avoid { (4, 4) } else { (3, 3) },
                        "{name}"
                    );
                }
            }
        }
    }
}

#[test]
fn damage_groups_use_turn_history_subtypes_and_live_attackers() {
    for name in ["Sandstorm", "Scorch the Fields", "Inflame"] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let h = put(&mut g, Q, "Soul Warden", Zone::Battlefield);
        let land = put(&mut g, Q, "Island", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        if name == "Sandstorm" {
            attack(&mut g, a);
            g.state.players[0].mana = [8; 6];
        }
        if name == "Inflame" {
            let burn = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, burn, Some(Target::Card(b)));
            settle(&mut g);
        }
        cast(
            &mut g,
            spell,
            (name == "Scorch the Fields").then_some(Target::Card(land)),
        );
        settle(&mut g);
        assert_eq!(g.object_view(a).damage, i128::from(name == "Sandstorm"));
        assert_eq!(g.object_view(b).zone == Zone::Graveyard, name == "Inflame");
        for id in [h, land] {
            assert_eq!(
                g.object_view(id).zone == Zone::Graveyard,
                name == "Scorch the Fields"
            );
        }
    }
}

#[test]
fn blockers_and_blocked_attackers_are_distinct_groups() {
    for name in ["Ambush", "Piety", "Rally", "Smite"] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let c = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        attack(&mut g, a);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(
            &mut g,
            Action::Block {
                blocker: b,
                attacker: a,
            },
        );
        act(&mut g, Action::FinishBlockers);
        g.state.players[0].mana = [8; 6];
        if name == "Smite" {
            act(&mut g, Action::AnnounceCast { card: spell });
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(b),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(a),
                },
            );
            pay(&mut g);
            g.move_object(b, Zone::Graveyard);
        } else {
            cast(&mut g, spell, None);
        }
        settle(&mut g);
        match name {
            "Ambush" => {
                assert!(g.keywords(b).contains(Keywords::FIRST_STRIKE));
                assert!(!g.keywords(a).contains(Keywords::FIRST_STRIKE));
            }
            "Piety" => assert_eq!(stats(&g, b), (3, 6)),
            "Rally" => assert_eq!(stats(&g, b), (4, 4)),
            _ => assert_eq!(g.object_view(a).zone, Zone::Graveyard),
        }
        assert_eq!(stats(&g, c), (3, 3));
    }
}

#[test]
fn combat_restrictions_track_turn_and_late_entrants() {
    for name in [
        "Awe for the Guilds",
        "Pyrophobia",
        "Off Balance",
        "Boiling Blood",
        "Incite",
        "Elemental Uprising",
    ] {
        let mut g = scenario(P);
        let a = put(
            &mut g,
            P,
            if name == "Elemental Uprising" {
                "Forest"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let s = put(&mut g, P, name, Zone::Hand);
        let subject = if name == "Pyrophobia" { b } else { a };
        cast(
            &mut g,
            s,
            (name != "Awe for the Guilds").then_some(Target::Card(subject)),
        );
        settle(&mut g);
        let late = put(
            &mut g,
            Q,
            if name == "Pyrophobia" {
                "Universal Automaton"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        if name == "Elemental Uprising" {
            assert_eq!(stats(&g, a), (4, 4));
            assert!(g.has_subtype(a, "Elemental"));
            assert!(g.keywords(a).contains(Keywords::HASTE));
        }
        if name == "Boiling Blood" {
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
        if name == "Incite" {
            assert_eq!(g.object_view(a).colors, 8);
        }
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        if name == "Off Balance" {
            reject(&mut g, Action::Attack { card: a });
            continue;
        }
        if matches!(name, "Incite" | "Boiling Blood") {
            reject(&mut g, Action::FinishAttackers);
        }
        apply_raw_and_index(&mut g, Action::Attack { card: a });
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        if matches!(name, "Awe for the Guilds" | "Pyrophobia") {
            reject(
                &mut g,
                Action::Block {
                    blocker: late,
                    attacker: a,
                },
            );
        }
        if name == "Awe for the Guilds" {
            reject(
                &mut g,
                Action::Block {
                    blocker: b,
                    attacker: a,
                },
            );
        }
        if name == "Elemental Uprising" {
            reject(&mut g, Action::FinishBlockers);
            act(
                &mut g,
                Action::Block {
                    blocker: b,
                    attacker: a,
                },
            );
        }
    }
}

#[test]
fn delayed_discard_and_non_aura_destruction() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Ideas Unbound", Zone::Hand);
    let extra = put(&mut g, P, "Island", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 4);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::End);
    pass_pair(&mut g);
    for _ in 0..3 {
        choose(
            &mut g,
            |a| matches!(a,Action::Discard{card} if *card!=extra),
        );
    }
    settle(&mut g);
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.object_view(extra).zone, Zone::Hand);
    let mut g = scenario(P);
    let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(a)));
    settle(&mut g);
    let ench = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let spell = put(&mut g, P, "Tranquil Domain", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(g.object_view(ench).zone, Zone::Graveyard);
}

#[test]
fn destruction_ignores_only_regeneration_and_keeps_noncreature_filters() {
    for name in [
        "Afterlife",
        "Befoul",
        "Dark Banishing",
        "Death Rattle",
        "Fissure",
        "Flesh to Dust",
        "Pillage",
        "Reprisal",
        "Fatal Blow",
        "Terminate",
        "Terror",
        "Toxic Stench",
        "Plague Spores",
    ] {
        let mut g = scenario(P);
        let body = if name == "Pillage" {
            "Bone Saw"
        } else {
            "Shivan Dragon"
        };
        let victim = put(&mut g, Q, body, Zone::Battlefield);
        let land = put(&mut g, Q, "Forest", Zone::Battlefield);
        let wrong = put(
            &mut g,
            Q,
            if name == "Death Rattle" {
                "Grizzly Bears"
            } else {
                "Vampire Nighthawk"
            },
            Zone::Battlefield,
        );
        if name == "Toxic Stench" {
            for _ in 0..7 {
                put(&mut g, P, "Forest", Zone::Graveyard);
            }
        }
        if name == "Fatal Blow" {
            let burn = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, burn, Some(Target::Card(victim)));
            settle(&mut g);
        }
        let spell = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        if matches!(
            name,
            "Befoul"
                | "Dark Banishing"
                | "Death Rattle"
                | "Fatal Blow"
                | "Pillage"
                | "Terror"
                | "Toxic Stench"
                | "Reprisal"
                | "Plague Spores"
        ) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(wrong),
                },
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        if name == "Plague Spores" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(land),
                },
            );
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        let mut insulated = g.clone();
        insulated.set_counters(victim, Counters::of(CounterKind::Shield, 1));
        settle(&mut insulated);
        assert_eq!(
            insulated.object_view(victim).zone,
            Zone::Battlefield,
            "{name}"
        );
        assert_eq!(insulated.counter_count(victim, CounterKind::Shield), 0);
        assert_eq!(
            insulated.object_view(land).zone == Zone::Graveyard,
            name == "Plague Spores"
        );
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            g.object_view(land).zone == Zone::Graveyard,
            name == "Plague Spores"
        );
        if name == "Afterlife" {
            let token = g.controlled_token_ids(Q).next().unwrap();
            assert_eq!(stats(&g, token), (1, 1));
            assert!(g.keywords(token).contains(Keywords::FLYING));
        }
    }
}
