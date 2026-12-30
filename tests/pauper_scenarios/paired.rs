use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::choose_targets;
#[test]
fn independent_target_groups_allow_or_require_different_objects() {
    for (name, a, b, different) in [
        ("Agony Warp", (-3, 0), (0, -3), false),
        ("Consume Strength", (2, 2), (-2, -2), true),
        ("Leeching Bite", (1, 1), (-1, -1), true),
        ("Steal Strength", (1, 1), (-1, -1), true),
        ("Martial Glory", (3, 0), (0, 3), false),
        ("Common Bond", (1, 1), (1, 1), false),
        ("Seeds of Strength", (1, 1), (1, 1), false),
    ] {
        for same in [false, true] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            let one = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
            let two = put(&mut g, P.other(), "Colossal Dreadmaw", Zone::Battlefield);
            act(&mut g, Action::AnnounceCast { card });
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(one),
                },
            );
            if different {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(one),
                    },
                );
            }
            let repeat = same && !different;
            let mut rest = vec![Target::Card(if repeat { one } else { two })];
            let third = if name == "Seeds of Strength" {
                rest.push(Target::Card(one));
                1
            } else {
                0
            };
            choose_targets(&mut g, &rest);
            pay(&mut g);
            settle(&mut g);
            let (x, y) = if repeat { b } else { (0, 0) };
            assert_eq!(
                stats(&g, one),
                (5 + a.0 + x + third, 5 + a.1 + y + third),
                "{name}"
            );
            assert_eq!(stats(&g, two), (6 + b.0 - x, 6 + b.1 - y), "{name}");
            if name == "Common Bond" {
                assert_eq!(
                    g.counter_count(one, CounterKind::PlusOne),
                    if repeat { 2 } else { 1 }
                );
            }
        }
    }
}
#[test]
fn fighting_and_one_sided_damage_use_the_first_creatures_current_power() {
    for (name, bonus, fight) in [
        ("Fall of the Hammer", 0, false),
        ("Soul's Fire", 0, false),
        ("Mutant's Prey", 0, true),
        ("Pit Fight", 0, true),
        ("Smell Fear", 0, true),
        ("Swift Kick", 1, true),
        ("Wild Instincts", 2, true),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let target = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
        if name == "Mutant's Prey" {
            g.add_counter(source, CounterKind::PlusOne, 1);
        }
        act(&mut g, Action::AnnounceCast { card: id });
        if name == "Pit Fight" {
            act(&mut g, Action::ChooseSpellCost { cost: 0 });
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        if name != "Soul's Fire" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(target)]);
        pay(&mut g);
        if name == "Smell Fear" {
            super::keywords::pass_pair(&mut g);
            if g.legal_actions().contains(&Action::FinishProliferate) {
                act(&mut g, Action::FinishProliferate);
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            g.object_view(source).damage,
            if fight { 2 } else { 0 },
            "{name}"
        );
        assert_eq!(
            stats(&g, source).0,
            3 + bonus + i128::from(name == "Mutant's Prey"),
            "{name}"
        );
    }
}
#[test]
fn souls_fire_uses_the_creatures_current_power_and_lifelink_against_a_player() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Healer's Hawk", Zone::Battlefield);
    let spell = put(&mut g, P, "Soul's Fire", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(source), Target::Player(P.other())],
    );

    let mut removed = g.clone();
    let bounce = put(&mut removed, P, "Unsummon", Zone::Hand);
    cast(&mut removed, bounce, Some(Target::Card(source)));
    settle(&mut removed);
    assert_eq!(removed.object_view(source).zone, Zone::Hand);
    assert_eq!(removed.state.players[1].life, 20);

    let pump = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, pump, Some(Target::Card(source)));
    super::keywords::pass_pair(&mut g);
    act(&mut g, Action::Pass);
    crate::flows::apply_raw_and_index(&mut g, Action::Pass);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(g.state.players[0].life, 24);
}

#[test]
fn simultaneous_damage_separates_the_player_and_creature_amounts() {
    for (name, a, b) in [
        ("Cunning Strike", 2, 2),
        ("Hungry Flames", 3, 2),
        ("Lunge", 2, 2),
        ("Punish the Enemy", 3, 3),
        ("Shower of Sparks", 1, 1),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let victim = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
        let mut pair = [Target::Card(victim), Target::Player(P.other())];
        if name == "Punish the Enemy" {
            pair.reverse();
        }
        announce(&mut g, source, &pair);
        settle(&mut g);
        assert_eq!(g.object_view(victim).damage, a, "{name}");
        assert_eq!(g.state.players[1].life, 20 - b, "{name}");
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Cunning Strike" { 1 } else { 0 }
        );
    }
}
#[test]
fn paired_targets_keep_their_own_zone_and_controller_restrictions() {
    for (name, kind) in [
        ("Churning Eddy", "land"),
        ("Peel from Reality", "peel"),
        ("Aether Tradewinds", "both"),
        ("Displace", "blink"),
        ("Infernal Rebirth", "recover"),
        ("Step Through", "bounce"),
        ("Travel Preparations", "counters"),
        ("Scarab Feast", "exile"),
        ("Early Frost", "tap"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let zone = if matches!(kind, "recover" | "exile") {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        let a = put(
            &mut g,
            P,
            if matches!(kind, "tap" | "both") {
                "Island"
            } else {
                "Grizzly Bears"
            },
            zone,
        );
        let b = put(
            &mut g,
            if matches!(kind, "blink" | "recover" | "exile") {
                P
            } else {
                P.other()
            },
            if matches!(kind, "land" | "tap") {
                "Forest"
            } else {
                "Hill Giant"
            },
            zone,
        );
        let before = [g.object_ref(a), g.object_ref(b)];
        announce(&mut g, source, &[Target::Card(a), Target::Card(b)]);
        settle(&mut g);
        for old in before {
            let id = old.card;
            match kind {
                "tap" => assert!(g.object_view(id).tapped),
                "blink" => {
                    assert!(g.on_battlefield(id));
                    assert_ne!(old, g.object_ref(id));
                }
                "counters" => assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1),
                "exile" => assert_eq!(g.object_view(id).zone, Zone::Exile),
                _ => assert_eq!(g.object_view(id).zone, Zone::Hand, "{name}"),
            }
        }
    }
}
