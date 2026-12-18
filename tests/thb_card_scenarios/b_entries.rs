//! Target eligibility, delayed information and costs on entry and death triggers.
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, None);
    passes(g);
    id
}

#[test]
fn lamia_requires_a_private_search_then_discounts_the_found_escape_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let fuel = [(); 3].map(|_| put(&mut g, p, "Swamp", Zone::Graveyard));
    let found = put(&mut g, p, "Fruit of Tizerus", Zone::Library);
    let land = put(&mut g, p, "Mountain", Zone::Library);
    let lamia = enter(&mut g, p, "Gravebreaker Lamia");
    assert!(g.keywords(lamia).contains(Keywords::LIFELINK));
    let rng = g.state.rng;
    passes(&mut g);
    assert!(g.observe(p).search_choice.is_some());
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::FinishSearch);
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: land })
    );
    branch(&mut g, Action::ChooseSearch { card: found });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(found).zone, Zone::Graveyard);
    let unmodified = put(&mut g, p, "Murder", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: unmodified });
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
    let escape = escape_action(&g, found, None);
    let mut gone = g.clone();
    gone.move_object(lamia, Zone::Exile);
    reject(&mut gone, escape.clone());
    branch(&mut g, escape);
    aim(&mut g, Target::Player(p.other()));
    pay_escape(&mut g, &fuel);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn deathtouch_creatures_mill_different_counts_and_only_triton_gains_life() {
    let p = Player::P1;
    for (name, count, life) in [("Mire Triton", 2, 22), ("Venomous Hierophant", 3, 20)] {
        let mut g = scenario(p);
        let ids = ["Mountain", "Swamp", "Island"].map(|name| put(&mut g, p, name, Zone::Library));
        let id = enter(&mut g, p, name);
        settle(&mut g);
        assert!(g.keywords(id).contains(Keywords::DEATHTOUCH));
        assert_eq!(g.state.players[p.index()].life, life);
        assert_eq!(g.state.players[p.index()].library.len(), 11 - count);
        assert_eq!(g.state.players[p.other().index()].library.len(), 8);
        for (i, id) in ids.into_iter().rev().enumerate() {
            assert_eq!(
                g.object_view(id).zone,
                if i < count {
                    Zone::Graveyard
                } else {
                    Zone::Library
                }
            );
        }
    }
}

#[test]
fn harpy_exiles_even_a_land_but_only_from_the_other_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Plains", Zone::Graveyard);
    let card = enter(&mut g, p, "Scavenging Harpy");
    assert!(g.keywords(card).contains(Keywords::FLYING));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    aim(&mut g, Target::Card(foreign));
    settle(&mut g);
    assert_eq!(g.object_view(foreign).zone, Zone::Exile);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn omens_flash_in_on_an_opposing_turn_then_pay_their_own_color_to_scry_two() {
    let p = Player::P1;
    for (name, dead, payment) in [
        ("Omen of the Dead", true, [0, 0, 1, 0, 0, 2]),
        ("Omen of the Forge", false, [0, 0, 0, 1, 0, 2]),
    ] {
        let mut g = scenario(p);
        g.state.active = p.other();
        let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let own_land = put(&mut g, p, "Forest", Zone::Graveyard);
        let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
        let bottom = put(&mut g, p, "Mountain", Zone::Library);
        let top = put(&mut g, p, "Plains", Zone::Library);
        let card = enter(&mut g, p, name);
        if dead {
            for id in [own_land, foreign] {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(id),
                    },
                );
            }
            aim(&mut g, Target::Card(creature));
        } else {
            aim(&mut g, Target::Player(p.other()));
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(creature).zone,
            if dead { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(
            g.state.players[p.other().index()].life,
            if dead { 20 } else { 18 }
        );
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = payment;
        branch(
            &mut g,
            Action::Activate {
                card,
                ability: 0,
                payment,
                target: None,
                counter_payment: Counters::default(),
            },
        );
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        passes(&mut g);
        assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2);
        assert!(g.observe(p.other()).library_choice.is_none());
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: bottom,
                destination: LibraryDestination::Bottom,
            },
        );
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].library[0], bottom);
        assert_eq!(g.top_library_card(p), Some(top));
    }
}

#[test]
fn berserker_can_target_itself_for_only_the_rest_of_the_turn() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let id = enter(&mut g, p, "Rage-Scarred Berserker");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(ally)
    }));
    aim(&mut g, Target::Card(id));
    settle(&mut g);
    assert_eq!(stats(&g, id), (6, 4));
    assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(stats(&g, id), (5, 4));
    assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn physician_and_celebrant_target_only_enemies_and_only_celebrant_hits_a_walker() {
    let p = Player::P1;
    for (name, damage) in [("Grim Physician", false), ("Careless Celebrant", true)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 3);
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(source)));
        passes(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        for target in [Target::Card(ally), Target::Player(p.other())] {
            reject(&mut g, Action::ChooseTarget { target });
        }
        if damage {
            let mut child = g.clone();
            aim(&mut child, Target::Card(walker));
            settle(&mut child);
            assert_eq!(child.counter_count(walker, CounterKind::Loyalty), 1);
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(walker),
                },
            );
        }
        aim(&mut g, Target::Card(enemy));
        settle(&mut g);
        assert_eq!(stats(&g, enemy), if damage { (3, 3) } else { (2, 2) });
        assert_eq!(g.object_view(enemy).damage, if damage { 2 } else { 0 });
        g.state.step = Step::End;
        passes(&mut g);
        assert_eq!(stats(&g, enemy), (3, 3));
    }
}

#[test]
fn irreverent_revelers_choose_a_legal_destroy_mode_or_temporary_haste() {
    let p = Player::P0;
    for (artifact, mode) in [(false, 1), (true, 0), (true, 1)] {
        let mut g = scenario(p);
        let target = artifact.then(|| put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield));
        let id = enter(&mut g, p, "Irreverent Revelers");
        if !artifact {
            reject(&mut g, Action::ChooseMode { mode: 0 });
        }
        branch(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
            aim(&mut g, Target::Card(target.unwrap()));
        }
        settle(&mut g);
        if let Some(target) = target {
            assert_eq!(
                g.object_view(target).zone,
                if mode == 0 {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
        assert_eq!(g.keywords(id).contains(Keywords::HASTE), mode == 1);
        g.state.step = Step::End;
        passes(&mut g);
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}
