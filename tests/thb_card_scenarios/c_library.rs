//! Search privacy, revealed groups, modal X and sacrifice before resolution.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P1;
fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn sacrifice(card: CardId, payment: Mana) -> Action {
    Action::Activate {
        card,
        ability: 0,
        target: None,
        payment,
        counter_payment: Counters::default(),
    }
}
fn intervention(g: &mut Game, mode: u16, x: u32) {
    let card = put(g, P, "Nylea's Intervention", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 2, x];
    branch(g, Action::AnnounceCast { card });
    branch(g, Action::ChooseMode { mode });
    reject(g, Action::ChooseX { value: x + 1 });
    branch(g, Action::ChooseX { value: x });
    pay(g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
}

#[test]
fn intervention_search_limits_the_number_of_lands_but_allows_duplicates_and_zero() {
    for (x, picks) in [(0, 0), (2, 1), (2, 2)] {
        let mut g = scenario(P);
        let nonland = put(&mut g, P, "Bear Cub", Zone::Library);
        let matching = [(); 3].map(|_| put(&mut g, P, "Unknown Shores", Zone::Library));
        intervention(&mut g, 0, x);
        resolve(&mut g);
        let choice = g.observe(P).search_choice.unwrap();
        assert_eq!((choice.minimum, choice.maximum), (0, u64::from(x)));
        assert!(choice.reveal);
        assert!(g.observe(P.other()).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: nonland });
        for &card in &matching[..picks] {
            branch(&mut g, Action::ChooseSearch { card });
        }
        if picks == x as usize {
            reject(
                &mut g,
                Action::ChooseSearch {
                    card: matching[picks],
                },
            );
        }
        let before = g.state.rng;
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_ne!(before, g.state.rng);
        assert_eq!(g.hand_count(P), picks);
        for &card in &matching[..picks] {
            assert!(
                g.observe(P.other())
                    .known_hand
                    .contains(&g.object_ref(card))
            );
        }
    }
}

#[test]
fn intervention_damages_flyers_on_both_sides_at_resolution() {
    for x in [0, 1, 2] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
        let normal = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
        intervention(&mut g, 1, x);
        g.grant_keyword_effects(&[own], g.object_ref(own), Keywords::FLYING);
        settle(&mut g);
        for id in [own, enemy] {
            if x == 2 {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert_eq!(g.object_view(id).damage, 2 * i128::from(x));
            }
        }
        assert_eq!(g.object_view(normal).damage, 0);
        assert_eq!(g.hand_count(P), 0);
    }
}

#[test]
fn pursuit_reveals_four_and_allows_neither_either_or_one_of_each_kind() {
    for name in ["Relentless Pursuit", "In the Presence of Ages"] {
        let mut g = scenario(P);
        let outside = put(&mut g, P, "Island", Zone::Library);
        let shown = ["Unknown Shores", "Forest", "Bear Cub", "Hill Giant"]
            .map(|name| put(&mut g, P, name, Zone::Library));
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, None);
        resolve(&mut g);
        let view = g.observe(P.other()).library_selection.unwrap();
        assert!(view.public);
        assert_eq!(view.remaining.len(), 4);
        reject(&mut g, Action::SelectLibrary { card: outside });
        for picks in [vec![], vec![0], vec![2], vec![0, 2], vec![2, 0]] {
            let mut child = g.clone();
            for &index in &picks {
                branch(&mut child, Action::SelectLibrary { card: shown[index] });
                reject(
                    &mut child,
                    Action::SelectLibrary {
                        card: shown[index + 1],
                    },
                );
            }
            branch(&mut child, Action::FinishLibrarySelection);
            settle(&mut child);
            for (i, &id) in shown.iter().enumerate() {
                if picks.contains(&i) {
                    assert_eq!(child.object_view(id).zone, Zone::Hand);
                    assert!(
                        child
                            .observe(P.other())
                            .known_hand
                            .contains(&child.object_ref(id))
                    );
                } else {
                    assert_eq!(child.object_view(id).zone, Zone::Graveyard);
                }
            }
            assert_eq!(
                child.state.players[P.index()].library.last(),
                Some(&outside)
            );
        }
    }
}

#[test]
fn amulet_sacrifices_up_front_and_searches_privately_for_a_revealed_basic() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Traveler's Amulet", Zone::Battlefield);
    let wrong = put(&mut g, P, "Unknown Shores", Zone::Library);
    let basic = put(&mut g, P, "Island", Zone::Library);
    let one = [0, 0, 0, 0, 0, 1];
    g.state.players[P.index()].mana = one;
    branch(&mut g, sacrifice(artifact, one));
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    resolve(&mut g);
    assert!(g.observe(P.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    let mut miss = g.clone();
    let before = g.state.rng;
    branch(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_ne!(before, miss.state.rng);
    assert_eq!(miss.hand_count(P), 0);
    branch(&mut g, Action::ChooseSearch { card: basic });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(before, g.state.rng);
    assert!(
        g.observe(P.other())
            .known_hand
            .contains(&g.object_ref(basic))
    );
}

#[test]
fn omen_flashes_in_on_opposing_turn_may_skip_search_then_sacrifices_to_scry_two() {
    let mut g = scenario(P.other());
    g.state.priority = P;
    let omen = put(&mut g, P, "Omen of the Hunt", Zone::Hand);
    let wrong = put(&mut g, P, "Unknown Shores", Zone::Library);
    let basic = put(&mut g, P, "Mountain", Zone::Library);
    cast(&mut g, omen, None);
    resolve(&mut g);
    resolve(&mut g);
    let mut skip = g.clone();
    let before = g.state.rng;
    branch(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(before, skip.state.rng);
    assert_eq!(skip.object_view(basic).zone, Zone::Library);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(P.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    branch(&mut g, Action::ChooseSearch { card: basic });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(before, g.state.rng);
    assert_eq!(g.object_view(basic).zone, Zone::Battlefield);
    assert!(g.object_view(basic).tapped);
    g.state.priority = P;
    let cost = [0, 0, 0, 0, 1, 2];
    g.state.players[P.index()].mana = cost;
    branch(&mut g, sacrifice(omen, cost));
    assert_eq!(g.object_view(omen).zone, Zone::Graveyard);
    resolve(&mut g);
    let look = g.observe(P).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 2);
    assert!(g.observe(P.other()).library_choice.is_none());
    for card in look.remaining {
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    settle(&mut g);
}
