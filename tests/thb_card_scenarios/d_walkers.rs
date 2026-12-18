//! Planeswalker Deck searches and loyalty modes, plus the Minotaur search.
use super::d_casts::walker;
use super::d_library::{P, Q, passes, play, target, use_ability};
use crate::flows;
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const ELSPETH: &str = "Elspeth, Undaunted Hero";
const ASHIOK: &str = "Ashiok, Sculptor of Fears";
const HOPLITE: &str = "Sunlit Hoplite";

#[test]
fn devotee_and_forerunner_can_decline_or_reveal_only_their_own_exact_planeswalker() {
    for (name, desired, wrong, active) in [
        ("Elspeth's Devotee", ELSPETH, "Elspeth, Sun's Nemesis", P),
        ("Ashiok's Forerunner", ASHIOK, "Ashiok, Nightmare Muse", Q),
    ] {
        let mut g = scenario(active);
        let grave = put(&mut g, P, desired, Zone::Graveyard);
        let top = put(&mut g, P, desired, Zone::Library);
        let other = put(&mut g, P, wrong, Zone::Graveyard);
        let secret = put(&mut g, P, "Shock", Zone::Library);
        if active == Q {
            act(&mut g, Action::Pass);
        }
        let source = play(&mut g, name, None);
        passes(&mut g);
        passes(&mut g);
        assert_eq!(stats(&g, source), (3, 3));
        assert_eq!(g.keywords(source).contains(Keywords::FLASH), active == Q);
        let before = g.state.players[P.index()].library.clone();
        for (library, graveyard, pick) in [
            (false, false, None),
            (true, false, Some(top)),
            (false, true, Some(grave)),
            (true, true, Some(grave)),
        ] {
            let mut child = g.clone();
            branch(&mut child, Action::ChooseSearchZones { library, graveyard });
            reject(&mut child, Action::ChooseSearch { card: other });
            if library {
                assert!(child.observe(Q).zone_search.unwrap().cards.is_none());
            }
            if let Some(card) = pick {
                branch(&mut child, Action::ChooseSearch { card });
                if library && graveyard {
                    // Replacing a valid selection is still legal. The policy must be
                    // able to finish even with another matching copy available.
                    let view = child.observe(P);
                    assert!(view.actions.contains(&Action::ChooseSearch { card: top }));
                    let selected =
                        rustmage::policy::smoke_index_from_observation(&view, &view.actions);
                    assert_eq!(view.actions[selected], Action::FinishSearch);
                }
            }
            branch(&mut child, Action::FinishSearch);
            settle(&mut child);
            if let Some(id) = pick {
                assert_eq!(child.object_view(id).zone, Zone::Hand);
                assert!(child.observe(Q).known_hand.contains(&child.object_ref(id)));
            } else {
                assert_eq!(child.hand_count(P), 0);
            }
            assert_eq!(child.state.players[P.index()].library == before, !library);
            assert!(!child.observe(Q).objects.iter().any(|o| o.id == secret));
        }
    }
}

#[test]
fn elspeth_can_distribute_one_counter_to_each_of_up_to_two_different_creatures() {
    let (mut g, id) = walker(ELSPETH, 5);
    let ids = [P, Q, P].map(|owner| put(&mut g, owner, "Bear Cub", Zone::Battlefield));
    for count in 0..=2 {
        let mut child = g.clone();
        flows::announce_activation(&mut child, id, 0);
        reject(&mut child, target(id));
        for &card in &ids[..count] {
            branch(&mut child, target(card));
            reject(&mut child, target(card));
        }
        if count == 2 {
            reject(&mut child, target(ids[2]));
        }
        if child.legal_actions().contains(&Action::FinishTargets) {
            act(&mut child, Action::FinishTargets);
        }
        if matches!(child.state.pending, Pending::PayCosts { .. }) {
            pay(&mut child);
        }
        assert_eq!(child.counter_count(id, CounterKind::Loyalty), 7);
        settle(&mut child);
        for (i, card) in ids.into_iter().enumerate() {
            assert_eq!(
                child.counter_count(card, CounterKind::PlusOne),
                u64::from(i < count)
            );
        }
    }
}

#[test]
fn elspeth_search_is_required_and_the_hoplite_checks_live_turn_and_controller() {
    let (mut g, id) = walker(ELSPETH, 5);
    let grave = put(&mut g, P, HOPLITE, Zone::Graveyard);
    let top = put(&mut g, P, HOPLITE, Zone::Library);
    let other = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let before = g.state.players[P.index()].library.clone();
    use_ability(&mut g, id, 1, &[]);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 3);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseSearchZones {
            library: false,
            graveyard: false,
        },
    );
    for (library, graveyard, card) in [
        (false, true, grave),
        (true, false, top),
        (true, true, grave),
    ] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseSearchZones { library, graveyard });
        reject(&mut child, Action::ChooseSearch { card: other });
        if graveyard {
            reject(&mut child, Action::FinishSearch);
        } else {
            let mut fail = child.clone();
            act(&mut fail, Action::FinishSearch);
            settle(&mut fail);
            assert_eq!(fail.object_view(card).zone, Zone::Library);
            assert_ne!(fail.state.players[P.index()].library, before);
        }
        act(&mut child, Action::ChooseSearch { card });
        branch(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_eq!(child.state.players[P.index()].library == before, !library);
        assert!(child.on_battlefield(card));
        assert_eq!(stats(&child, card), (3, 1));
        assert!(child.keywords(card).contains(Keywords::FIRST_STRIKE));
        child.finish_cleanup();
        assert_eq!(stats(&child, card), (3, 1));
        assert!(!child.keywords(card).contains(Keywords::FIRST_STRIKE));
        child.change_controller(child.object_ref(id), Q);
        assert_eq!(stats(&child, card), (2, 1));
    }
}

#[test]
fn elspeth_samples_white_devotion_on_resolution_and_only_boosts_the_current_team() {
    let (mut g, id) = walker(ELSPETH, 5);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, 3);
    use_ability(&mut g, id, 2, &[]);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let source = put(&mut g, P, "Eidolon of Inspiration", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, source), (4, 4));
    g.move_object(source, Zone::Hand);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, own), (4, 4));
    assert!(g.keywords(own).contains(Keywords::FLYING));
    for card in [enemy, late] {
        assert_eq!(stats(&g, card), (2, 2));
        assert!(!g.keywords(card).contains(Keywords::FLYING));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, own), (2, 2));
    assert!(!g.keywords(own).contains(Keywords::FLYING));
}

#[test]
fn swimmer_needs_one_large_graveyard_and_a_friendly_ashiok_for_evasion() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Swimmer in Nightmares", Zone::Battlefield);
        let defender = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        for _ in 0..9 {
            put(&mut g, owner, "Forest", Zone::Graveyard);
        }
        put(&mut g, owner.other(), "Shock", Zone::Graveyard);
        assert_eq!(stats(&g, card), (1, 4));
        let tenth = put(&mut g, owner, "Shock", Zone::Graveyard);
        assert_eq!(stats(&g, card), (4, 4));
        let walker = put(&mut g, Q, ASHIOK, Zone::Battlefield);
        assert!(g.can_block_pair(defender, card));
        g.change_controller(g.object_ref(walker), P);
        assert!(!g.can_block_pair(defender, card));
        g.move_object(tenth, Zone::Exile);
        assert_eq!(stats(&g, card), (1, 4));
        g.move_object(walker, Zone::Hand);
        assert!(g.can_block_pair(defender, card));
    }
}

#[test]
fn sculptor_draws_first_and_mills_both_then_can_reanimate_from_either_side() {
    let (mut g, id) = walker(ASHIOK, 4);
    let mine = put(&mut g, P, "Bear Cub", Zone::Library);
    let land = put(&mut g, P, "Forest", Zone::Library);
    let draw = put(&mut g, P, "Opt", Zone::Library);
    let their = put(&mut g, Q, "Hill Giant", Zone::Library);
    let foreign = put(&mut g, Q, "Shock", Zone::Library);
    let devourer = put(&mut g, P, "Devourer of Memory", Zone::Battlefield);
    use_ability(&mut g, id, 0, &[]);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 6);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    for card in [mine, land, their, foreign] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(stats(&g, devourer), (3, 2));
    g.finish_cleanup();
    g.finish_cleanup();
    flows::advance(&mut g, |g| g.state.step == Step::Main1);
    flows::announce_activation(&mut g, id, 1);
    for card in [land, foreign] {
        reject(&mut g, target(card));
    }
    for (card, owner) in [(mine, P), (their, Q)] {
        let mut child = g.clone();
        branch(&mut child, target(card));
        if matches!(child.state.pending, Pending::PayCosts { .. }) {
            pay(&mut child);
        }
        assert_eq!(child.counter_count(id, CounterKind::Loyalty), 1);
        settle(&mut child);
        let view = child.object_view(card);
        assert_eq!(
            (view.zone, view.owner, view.controller),
            (Zone::Battlefield, owner, P)
        );
    }
}

#[test]
fn sculptors_ultimate_takes_only_the_opponents_current_creatures_and_lasts_past_cleanup() {
    let (mut g, id) = walker(ASHIOK, 4);
    g.add_counter(id, CounterKind::Loyalty, 7);
    let first = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    flows::announce_activation(&mut g, id, 2);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    flows::choose_targets(&mut g, &[Target::Player(Q)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    settle(&mut g);
    let late = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    for card in [first, second] {
        assert_eq!(g.object_view(card).controller, P);
        assert!(g.state.objects[card as usize].summoning_sick);
    }
    g.finish_cleanup();
    for card in [first, second] {
        assert_eq!(g.object_view(card).controller, P);
    }
    for card in [land, late] {
        assert_eq!(g.object_view(card).controller, Q);
    }
    g.move_object(first, Zone::Exile);
    g.move_object(first, Zone::Battlefield);
    assert_eq!(g.object_view(first).controller, Q);
}

#[test]
fn deathbellow_privately_deploys_up_to_four_differently_named_minotaurs_then_shuffles() {
    let mut g = scenario(P);
    let party = [
        "Warden of the Chained",
        "Shatterskull Minotaur",
        "Barkform Harvester",
        "Skophos Warleader",
    ]
    .map(|name| put(&mut g, P, name, Zone::Library));
    let same = put(&mut g, P, "Warden of the Chained", Zone::Library);
    let other = put(&mut g, P, "Hill Giant", Zone::Library);
    let fifth = put(&mut g, P, "Taurean Mauler", Zone::Library);
    let before = g.state.players[P.index()].library.clone();
    play(&mut g, "Deathbellow War Cry", None);
    passes(&mut g);
    let view = g.observe(P).search_choice.unwrap();
    assert_eq!((view.minimum, view.maximum), (0, 4));
    assert!(g.observe(Q).search_choice.is_none());
    let mut fail = g.clone();
    branch(&mut fail, Action::FinishSearch);
    settle(&mut fail);
    assert_ne!(fail.state.players[P.index()].library, before);
    assert!(
        party
            .iter()
            .all(|&id| fail.object_view(id).zone == Zone::Library)
    );
    reject(&mut g, Action::ChooseSearch { card: other });
    for card in party {
        assert!(
            g.legal_actions()
                .contains(&Action::ChooseSearch { card: fifth })
        );
        branch(&mut g, Action::ChooseSearch { card });
        reject(&mut g, Action::ChooseSearch { card: same });
        assert!(!g.on_battlefield(card));
    }
    reject(&mut g, Action::ChooseSearch { card: fifth });
    branch(&mut g, Action::FinishSearch);
    while matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
    settle(&mut g);
    for id in party {
        assert!(g.on_battlefield(id) && !g.object_view(id).tapped);
    }
    for id in [other, same, fifth] {
        assert_eq!(g.object_view(id).zone, Zone::Library);
    }
    assert_eq!(g.state.players[P.index()].library.len(), before.len() - 4);
}
