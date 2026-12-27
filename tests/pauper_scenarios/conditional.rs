use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{choose_targets, tokens};
const Q: Player = Player::P1;

fn set_condition(g: &mut Game, condition: &str, enabled: bool) {
    let fixture = match condition {
        "metal" => {
            for _ in 0..if enabled { 3 } else { 2 } {
                put(g, P, "Bone Saw", Zone::Battlefield);
            }
            return;
        }
        "empty" => {
            if !enabled {
                put(g, P, "Swamp", Zone::Hand);
            }
            return;
        }
        "low" => {
            g.state.players[0].life = if enabled { 5 } else { 6 };
            return;
        }
        "land" => {
            if enabled {
                let card = put(g, P, "Forest", Zone::Hand);
                act(g, Action::PlayLand { card });
            }
            return;
        }
        "threshold" => {
            for _ in 0..if enabled { 7 } else { 6 } {
                put(g, P, "Swamp", Zone::Graveyard);
            }
            return;
        }
        "death" | "leave" => {
            let doomed = put(
                g,
                if condition == "leave" { P } else { Q },
                "Grizzly Bears",
                Zone::Battlefield,
            );
            if enabled {
                let shock = put(g, P, "Shock", Zone::Hand);
                cast(g, shock, Some(Target::Card(doomed)));
                settle(g);
            }
            return;
        }
        "large" => {
            if enabled {
                "Craw Wurm"
            } else {
                "Hill Giant"
            }
        }
        "faerie" if enabled => "Faerie Miscreant",
        "treefolk" if enabled => "Ironroot Treefolk",
        "dragon" if enabled => "Shivan Dragon",
        "artifact" | "equipment" if enabled => "Bone Saw",
        "vampire" | "faerie" | "treefolk" | "dragon" | "artifact" | "equipment" => "Forest",
        _ => panic!("{condition}"),
    };
    put(g, P, fixture, Zone::Battlefield);
}

#[test]
fn conditional_spells_change_outcome_at_the_printed_threshold() {
    for (name, condition, result, aim, normal, boosted) in [
        ("Tragic Slip", "death", "grow", "creature", -1, -13),
        ("Tragic Fall", "empty", "grow", "creature", -3, -13),
        ("Mirran Mettle", "metal", "grow", "creature", 2, 4),
        ("Groundswell", "land", "grow", "creature", 2, 4),
        ("Tomb Hex", "land", "grow", "creature", -2, -4),
        ("Thermal Blast", "threshold", "hit", "creature", 3, 5),
        ("Cackling Flames", "empty", "hit", "creature", 3, 5),
        ("Brimstone Volley", "death", "hit", "creature", 3, 5),
        ("Galvanic Blast", "metal", "hit", "creature", 2, 4),
        (
            "Hunger of the Howlpack",
            "death",
            "counters",
            "creature",
            1,
            3,
        ),
        ("Cabal Ritual", "threshold", "mana", "none", 3, 5),
        ("Feed the Clan", "large", "life", "none", 5, 10),
        ("Rest for the Weary", "land", "theirs", "player", 4, 8),
        ("Mysteries of the Deep", "land", "draw", "none", 2, 3),
        ("Gather the Townsfolk", "low", "human", "none", 2, 5),
        ("Dispatch", "metal", "exile", "creature", 0, 1),
        ("Temur Battle Rage", "large", "trample", "creature", 0, 1),
        ("Kamahl's Sledge", "threshold", "also", "creature", 0, 4),
        ("Swirling Sandstorm", "threshold", "hit", "none", 0, 5),
        ("Peppersmoke", "faerie", "shrink", "creature", 0, 1),
        (
            "Resourceful Return",
            "artifact",
            "recover",
            "creature",
            0,
            1,
        ),
        ("Rootgrapple", "treefolk", "land", "creature", 0, 1),
        ("Rancid Earth", "threshold", "quake", "creature", 0, 1),
        ("Decommission", "leave", "smash", "creature", 0, 3),
        ("Sarkhan's Rage", "dragon", "self", "creature", 2, 0),
        ("Strength of Arms", "equipment", "soldier", "creature", 0, 1),
        ("Vampire's Zeal", "vampire", "first", "creature", 0, 1),
        ("Misthios's Fury", "equipment", "extra", "creature", 0, 2),
    ] {
        for (enabled, n) in [(false, normal), (true, boosted)] {
            let n: i128 = n;
            let mut g = scenario(P);
            set_condition(&mut g, condition, enabled);
            let subject = match result {
                "recover" => put(&mut g, P, "Grizzly Bears", Zone::Graveyard),
                "land" | "quake" => put(&mut g, Q, "Island", Zone::Battlefield),
                "smash" => put(&mut g, Q, "Bone Saw", Zone::Battlefield),
                "first" if enabled => put(&mut g, Q, "Child of Night", Zone::Battlefield),
                "trample" => put(&mut g, Q, "Hill Giant", Zone::Battlefield),
                _ => put(&mut g, Q, "Scaled Wurm", Zone::Battlefield),
            };
            let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let target = match aim {
                "none" => None,
                "player" => Some(Target::Player(Q)),
                _ => Some(Target::Card(subject)),
            };
            let source = put(&mut g, P, name, Zone::Hand);
            let (power, toughness) = stats(&g, subject);
            let life = g.state.players[0].life;
            cast(&mut g, source, target);
            let black = g.state.players[0].mana[2];
            settle(&mut g);
            let draws = g.state.players[0].cards_drawn_this_turn;
            let delta = if result == "grow" && n < -toughness {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            };
            match result {
                "grow" => {
                    assert_eq!(g.object_view(subject).zone, delta, "{name} {enabled}");
                    if delta == Zone::Battlefield {
                        assert_eq!(
                            stats(&g, subject),
                            (power + n, toughness + n),
                            "{name} {enabled}"
                        );
                    }
                }
                "hit" => assert_eq!(g.object_view(subject).damage, n, "{name} {enabled}"),
                "counters" => assert_eq!(g.counter_count(subject, CounterKind::PlusOne), n as u64),
                "mana" => assert_eq!(g.state.players[0].mana[2], black + n as u32),
                "life" | "smash" => {
                    if result == "smash" {
                        assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
                    }
                    assert_eq!(g.state.players[0].life, life + n, "{name}");
                }
                "theirs" => assert_eq!(g.state.players[1].life, 20 + n),
                "human" => assert_eq!(
                    tokens(&g, P, Card::from_catalogue_id(5254)).len(),
                    n as usize
                ),
                "exile" => {
                    if enabled {
                        assert_eq!(g.object_view(subject).zone, Zone::Exile);
                    } else {
                        assert!(g.object_view(subject).tapped);
                    }
                }
                "trample" => {
                    assert!(g.keywords(subject).contains(Keywords::DOUBLE_STRIKE));
                    assert_eq!(g.keywords(subject).contains(Keywords::TRAMPLE), enabled);
                }
                "also" | "extra" => {
                    assert_eq!(
                        g.object_view(subject).damage,
                        if result == "also" { 4 } else { 3 }
                    );
                    assert_eq!(g.state.players[1].life, 20 - n, "{name}");
                }
                "draw" | "shrink" | "recover" | "land" => {
                    if result == "shrink" {
                        assert_eq!(stats(&g, subject), (power - 1, toughness - 1));
                    }
                    if result == "recover" {
                        assert_eq!(g.object_view(subject).zone, Zone::Hand);
                    }
                    if result == "land" {
                        assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
                    }
                    assert_eq!(i128::from(draws), n, "{name} {enabled}");
                }
                "quake" => {
                    assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
                    assert_eq!(g.object_view(other).damage, n);
                    for p in [P, Q] {
                        assert_eq!(g.state.players[p.index()].life, 20 - n);
                    }
                }
                "self" => {
                    assert_eq!(g.object_view(subject).damage, 5);
                    assert_eq!(g.state.players[0].life, 20 - n);
                }
                "soldier" | "first" => {
                    assert_eq!(stats(&g, subject), (power + 2, toughness + 2));
                    if result == "first" {
                        assert_eq!(
                            g.keywords(subject).contains(Keywords::FIRST_STRIKE),
                            enabled
                        );
                    } else {
                        assert_eq!(
                            tokens(&g, P, Card::from_catalogue_id(5241)).len(),
                            n as usize
                        );
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn low_life_adds_a_draw_to_the_counterspell() {
    for low in [false, true] {
        let mut g = scenario(Q);
        set_condition(&mut g, "low", low);
        let bear = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
        let snuff = put(&mut g, P, "Spell Snuff", Zone::Hand);
        cast(&mut g, bear, None);
        act(&mut g, Action::Pass);
        cast(&mut g, snuff, Some(Target::Spell(bear)));
        settle(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if low { 1 } else { 0 }
        );
    }
}

#[test]
fn an_artifact_prevents_the_discard_after_drawing() {
    for (name, n) in [("Artificer's Epiphany", 2), ("Tezzeret's Ambition", 3)] {
        for artifact in [false, true] {
            let mut g = scenario(P);
            set_condition(&mut g, "artifact", artifact);
            let source = put(&mut g, P, name, Zone::Hand);
            let top = put(&mut g, P, "Island", Zone::Library);
            cast(&mut g, source, None);
            pass_pair(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, n);
            if !artifact {
                act(&mut g, Action::Discard { card: top });
            }
            settle(&mut g);
            assert_eq!(
                g.object_view(top).zone,
                if artifact {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn ferocious_gives_the_bonus_before_the_fight() {
    for big in [false, true] {
        let mut g = scenario(P);
        set_condition(&mut g, "large", big);
        let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, "Savage Punch", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &[Target::Card(bear), Target::Card(giant)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.on_battlefield(bear), big);
        assert_eq!(g.on_battlefield(giant), !big);
        if big {
            assert_eq!(stats(&g, bear), (4, 4));
            assert_eq!(g.object_view(bear).damage, 3);
        }
    }
}
