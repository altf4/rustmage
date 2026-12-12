use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn clear_shot_and_duel_grow_the_friendly_creature_before_it_deals_damage() {
    let p = Player::P1;
    for (name, fight) in [("Clear Shot", false), ("Duel for Dominance", true)] {
        for coven in [false, true] {
            let mut g = scenario(p);
            let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
            if coven {
                put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
                put(&mut g, p, "Hill Giant", Zone::Battlefield);
            }
            let spell = put(&mut g, p, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card: spell });
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(rival),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(bear),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(rival),
                },
            );
            pay(&mut g);
            let mut gone = g.clone();
            gone.move_object(rival, Zone::Hand);
            settle(&mut gone);
            assert_eq!(
                stats(&gone, bear),
                if !fight || coven { (3, 3) } else { (2, 2) }
            );
            settle(&mut g);
            assert_eq!(
                g.object_view(rival).zone,
                if !fight || coven {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                g.object_view(bear).zone,
                if fight {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            if !fight {
                assert_eq!(g.object_view(bear).damage, 0);
                g.finish_cleanup();
                assert_eq!(stats(&g, bear), (2, 2));
            }
        }
    }
}

#[test]
fn might_checks_coven_after_the_boost_and_the_celestus_division_stays_fixed() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast_card(&mut g, "Might of the Old Ways", Some(Target::Card(a)));
    settle(&mut g);
    assert_eq!(stats(&g, a), (4, 4));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    let spell = put(&mut g, p, "Defend the Celestus", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::FinishTargets);
    for id in [a, b] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if_legal(&mut g, Action::FinishTargets);
    for amount in [1, 2] {
        act(&mut g, Action::AllocateTargetAmount { amount });
    }
    pay(&mut g);
    g.move_object(a, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.counter_count(b, CounterKind::PlusOne), 2);
}

#[test]
fn green_creatures_apply_their_own_entry_target_and_activated_abilities() {
    let p = Player::P1;
    let mut g = scenario(p);
    let elf = enter(&mut g, "Dawnhart Rejuvenator");
    assert_eq!(
        (g.state.players[p.index()].life, stats(&g, elf)),
        (23, (2, 4))
    );
    g.state.objects[elf as usize].summoning_sick = false;
    for color in 0..5 {
        let mut branch = g.clone();
        let mut output = [0; 6];
        output[color] = 1;
        act(
            &mut branch,
            Action::ActivateMana {
                card: elf,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: output,
            },
        );
        assert!(branch.object_view(elf).tapped);
    }
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let guide = cast_card(&mut g, "Timberland Guide", None);
    resolve_one(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    finish(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(guide, CounterKind::PlusOne), 0);
    for (name, cost, expected) in [("Pestilent Wolf", 3, (2, 2)), ("Snarling Wolf", 2, (3, 3))] {
        let mut g = scenario(p);
        let wolf = put(&mut g, p, name, Zone::Battlefield);
        let generic = cost - 1;
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, generic];
        activate(&mut g, wolf, 0);
        finish(&mut g);
        assert_eq!(stats(&g, wolf), expected);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(
            g.keywords(wolf).contains(Keywords::DEATHTOUCH),
            name == "Pestilent Wolf"
        );
        if name == "Snarling Wolf" {
            g.state.players[p.index()].mana = [8; 6];
            reject(
                &mut g,
                Action::AnnounceActivate {
                    card: wolf,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
        }
        g.finish_cleanup();
        assert!(!g.keywords(wolf).contains(Keywords::DEATHTOUCH));
    }
}

#[test]
fn vigilance_survives_both_bound_faces_and_plummet_requires_flying() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wolf = enter(&mut g, "Tireless Hauler");
    assert_eq!(stats(&g, wolf), (4, 5));
    assert!(g.keywords(wolf).contains(Keywords::VIGILANCE));
    g.become_day_night(DayNight::Night);
    assert_eq!(g.object_view(wolf).name, "Dire-Strain Brawler");
    assert_eq!(stats(&g, wolf), (6, 6));
    assert!(g.keywords(wolf).contains(Keywords::VIGILANCE));
    let bird = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let spell = put(&mut g, p, "Plummet", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wolf),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bird),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bird).zone, Zone::Graveyard);
    g.become_day_night(DayNight::Day);
    assert_eq!(g.object_view(wolf).name, "Tireless Hauler");
}
