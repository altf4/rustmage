//! Graveyard, hand and permanent choices in the black removal spells.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn remorse_reveals_the_whole_hand_but_a_land_is_only_eligible_in_the_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Agonizing Remorse", Zone::Hand);
    let land = put(&mut g, p.other(), "Swamp", Zone::Hand);
    let mut empty = g.clone();
    cast(&mut empty, card, Some(Target::Player(p.other())));
    settle(&mut empty);
    assert_eq!(empty.object_view(land).zone, Zone::Hand);
    assert_eq!(empty.state.players[p.index()].life, 19);

    let hand = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    let grave = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    branch(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    aim(&mut g, Target::Player(p.other()));
    pay(&mut g);
    let hidden = g.object_ref(hand);
    assert!(!g.observe(p).known_hand.contains(&hidden));
    resolve(&mut g);
    for viewer in [p, p.other()] {
        let view = g.observe(viewer);
        assert!(view.known_hand.contains(&hidden));
        assert!(view.known_hand.contains(&g.object_ref(land)));
        let choice = view.hand_choice.unwrap();
        assert_eq!(choice.candidates, [hidden, g.object_ref(grave)]);
        assert!(!choice.optional);
    }
    assert_eq!(g.actor(), Some(p));
    for object in [None, Some(g.object_ref(land))] {
        reject(&mut g, Action::ChooseHandCard { object });
    }
    for chosen in [hand, grave] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseHandCard {
                object: Some(g.object_ref(chosen)),
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Zone::Exile);
        assert_eq!(child.state.players[p.index()].life, 19);
        assert_eq!(child.state.players[p.other().index()].life, 20);
    }
}

#[test]
fn extinction_can_exile_a_planeswalker_and_surveil_while_final_death_needs_a_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let top = put(&mut g, p, "Island", Zone::Library);
    let card = put(&mut g, p, "Final Death", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    aim(&mut g, Target::Card(creature));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    let spell = put(&mut g, p, "Eat to Extinction", Zone::Hand);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for (victim, destination) in [
        (walker, LibraryDestination::Graveyard),
        (own, LibraryDestination::Top),
    ] {
        let mut child = g.clone();
        cast(&mut child, spell, Some(Target::Card(victim)));
        let mut fizzle = child.clone();
        fizzle.move_object(victim, Zone::Hand);
        settle(&mut fizzle);
        assert_eq!(fizzle.top_library_card(p), Some(top));
        resolve(&mut child);
        assert_eq!(child.object_view(victim).zone, Zone::Exile);
        branch(
            &mut child,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        settle(&mut child);
        assert_eq!(
            child.object_view(top).zone,
            if victim == walker {
                Zone::Graveyard
            } else {
                Zone::Library
            }
        );
    }
}

fn intervention(g: &mut Game, p: Player, mode: u16, value: u32) {
    let card = put(g, p, "Erebos's Intervention", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, value];
    branch(g, Action::AnnounceCast { card });
    branch(g, Action::ChooseMode { mode });
    reject(g, Action::ChooseX { value: value + 1 });
    branch(g, Action::ChooseX { value });
}

#[test]
fn intervention_needs_a_legal_creature_for_both_the_penalty_and_life() {
    let p = Player::P1;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    intervention(&mut g, p, 0, 2);
    aim(&mut g, Target::Card(target));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(target, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(stats(&g, target), (1, 1));
    assert_eq!(g.state.players[p.index()].life, 22);
    g.state.step = Step::End;
    resolve(&mut g);
    assert_eq!(stats(&g, target), (3, 3));
}

#[test]
fn intervention_exiles_up_to_twice_x_across_graveyards_but_keeps_stale_cards() {
    let p = Player::P0;
    for (x, n) in [(0, 0), (1, 1), (2, 4)] {
        let mut g = scenario(p);
        let ids = [p, p.other(), p, p.other(), p]
            .map(|seat| put(&mut g, seat, "Forest", Zone::Graveyard));
        intervention(&mut g, p, 1, x);
        let target = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        for &id in &ids[..n] {
            branch(&mut g, target(id));
            reject(&mut g, target(id));
        }
        if n as u32 == 2 * x {
            reject(&mut g, target(ids[n]));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        if n > 1 {
            g.move_object(ids[0], Zone::Hand);
            g.move_object(ids[0], Zone::Graveyard);
        }
        settle(&mut g);
        for (i, id) in ids.into_iter().enumerate() {
            let exiled = i < n && (n == 1 || i != 0);
            assert_eq!(
                g.object_view(id).zone,
                if exiled { Zone::Exile } else { Zone::Graveyard }
            );
        }
        assert_eq!(g.state.players[p.index()].life, 20);
    }
}

#[test]
fn pharikas_libation_targets_the_opponent_who_chooses_the_sacrifice() {
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Pharika's Libation", Zone::Hand);
    let own = put(&mut g, p, "Nyxborn Marauder", Zone::Battlefield);
    let both = put(&mut g, p.other(), "Nyxborn Brute", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card });
    for (mode, picked, invalid) in [(0, creature, enchantment), (1, enchantment, creature)] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        reject(
            &mut child,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        aim(&mut child, Target::Player(p.other()));
        pay(&mut child);
        resolve(&mut child);
        assert_eq!(child.actor(), Some(p.other()));
        let sacrifice = |id| Action::Sacrifice {
            object: g.object_ref(id),
        };
        for id in [own, invalid] {
            reject(&mut child, sacrifice(id));
        }
        assert!(child.legal_actions().contains(&sacrifice(both)));
        branch(&mut child, sacrifice(picked));
        settle(&mut child);
        assert_eq!(child.object_view(picked).zone, Zone::Graveyard);
        assert_eq!(child.object_view(both).zone, Zone::Battlefield);
    }
}

#[test]
fn funeral_rites_draws_before_milling_the_next_pair() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ids =
        ["Swamp", "Mountain", "Island", "Plains"].map(|name| put(&mut g, p, name, Zone::Library));
    let spell = put(&mut g, p, "Funeral Rites", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
    assert_eq!(g.hand_count(p), 2);
    for (i, id) in ids.into_iter().enumerate() {
        assert_eq!(
            g.object_view(id).zone,
            if i < 2 { Zone::Graveyard } else { Zone::Hand }
        );
    }
}
