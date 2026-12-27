use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::{advance, attack, cast_x, choose_targets};

#[test]
fn exact_x_targets_lock_in_the_selected_number() {
    for (name, kind) in [
        ("Death Denied", "return"),
        ("Malicious Advice", "tap"),
        ("Rats' Feast", "exile"),
        ("Shattered Crypt", "return"),
        ("Thrive", "counters"),
        ("Wave of Indifference", "block"),
        ("Word of Binding", "tap"),
    ] {
        let mut g = scenario(P);
        let zone = if matches!(kind, "return" | "exile") {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        let owner = if kind == "block" { P.other() } else { P };
        let first = put(&mut g, owner, "Hill Giant", zone);
        let second = put(&mut g, owner, "Grizzly Bears", zone);
        let wrong = put(&mut g, P.other(), "Island", Zone::Graveyard);
        let source = put(&mut g, P, name, Zone::Hand);
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: source });
        act(&mut g, Action::ChooseX { value: 2 });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        reject(&mut g, Action::FinishTargets);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        choose_targets(&mut g, &[Target::Card(second)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.state.players[0].life,
            if matches!(name, "Malicious Advice" | "Shattered Crypt") {
                18
            } else {
                20
            },
            "{name}"
        );
        for id in [first, second] {
            match kind {
                "exile" => assert_eq!(g.object_view(id).zone, Zone::Exile),
                "return" => assert_eq!(g.object_view(id).zone, Zone::Hand),
                "tap" => assert!(g.object_view(id).tapped),
                "counters" => assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1),
                "block" => {}
                _ => unreachable!(),
            }
        }
        if kind == "block" {
            attack(&mut g, attacker);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            for blocker in [first, second] {
                reject(&mut g, Action::Block { blocker, attacker });
            }
        }
    }
}
#[test]
fn damage_and_counters_are_divided_before_resolution() {
    for (name, amount) in [
        ("Rolling Thunder", 3),
        ("Elven Rite", 2),
        ("Splendid Agony", 2),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: source });
        if amount == 3 {
            act(&mut g, Action::ChooseX { value: 3 });
        }
        choose_targets(&mut g, &[Target::Card(a), Target::Card(b)]);
        reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
        act(&mut g, Action::AllocateTargetAmount { amount: amount - 1 });
        act(&mut g, Action::AllocateTargetAmount { amount: 1 });
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(b, Zone::Graveyard);
        for state in [&mut g, &mut stale] {
            settle(state);
            if amount == 3 {
                assert_eq!(state.object_view(a).damage, 2);
            } else {
                assert_eq!(
                    stats(state, a),
                    if name == "Elven Rite" { (4, 4) } else { (2, 2) }
                );
            }
        }
        if amount == 3 {
            assert_eq!(g.object_view(b).damage, 1);
        } else {
            assert_eq!(
                stats(&g, b),
                if name == "Elven Rite" { (3, 3) } else { (1, 1) }
            );
        }
    }
}
#[test]
fn x_mana_limits_the_return_and_the_pump() {
    let mut g = scenario(P);
    let small = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let big = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let spell = put(&mut g, P, "Stir the Grave", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    choose_targets(&mut g, &[Target::Card(small)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(small));
    let pump = put(&mut g, P, "Howl from Beyond", Zone::Hand);
    cast_x(&mut g, pump, 4, &[Target::Card(small)]);
    settle(&mut g);
    assert_eq!(stats(&g, small), (6, 2));
}
