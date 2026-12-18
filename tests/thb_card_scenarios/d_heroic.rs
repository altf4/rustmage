//! Cast ordinals, draw events, targeting, and constellation.
use super::a_stack::priority;
use super::d_library::{P, Q, passes, play, target};
use crate::flows;
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn hero_of_the_nyxborn_makes_a_soldier_then_boosts_the_current_team_for_own_casts() {
    let mut g = scenario(P);
    let hero = play(&mut g, "Hero of the Nyxborn", None);
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(token).card, Card::from_catalogue_id(5241));
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut hostile = g.clone();
    priority(&mut hostile, Q);
    play(&mut hostile, "Giant Growth", Some(Target::Card(hero)));
    assert_eq!(hostile.state.stack.len(), 1);
    settle(&mut hostile);
    assert_eq!(stats(&hostile, token), (1, 1));
    let mut copy = g.clone();
    play(&mut copy, "Galvanic Iteration", None);
    settle(&mut copy);
    play(&mut copy, "Giant Growth", Some(Target::Card(token)));
    passes(&mut copy);
    branch(
        &mut copy,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hero),
        },
    );
    act(&mut copy, Action::FinishStackTargets);
    settle(&mut copy);
    assert_eq!(stats(&copy, hero), (5, 5));
    assert_eq!(stats(&copy, token), (4, 4));

    let id = play(&mut g, "Infuriate", Some(Target::Card(hero)));
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Stack);
    assert_eq!(stats(&g, hero), (3, 2));
    assert_eq!(stats(&g, token), (2, 1));
    assert_eq!(stats(&g, foe), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 4));
    g.finish_cleanup();
    assert_eq!(stats(&g, hero), (2, 2));
    assert_eq!(stats(&g, token), (1, 1));
}

#[test]
fn eutropia_can_grant_flight_to_either_side_but_only_counters_survive_cleanup() {
    let mut g = scenario(P);
    let wizard = put(&mut g, P, "Eutropia the Twice-Favored", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    for (id, n) in [(wizard, 1), (enemy, 1), (wizard, 2)] {
        play(&mut g, "Eidolon of Inspiration", None);
        passes(&mut g);
        reject(&mut g, target(land));
        aim(&mut g, Target::Card(id));
        settle(&mut g);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), n);
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    g.finish_cleanup();
    flows::advance(&mut g, |g| g.state.step == Step::Main1);
    g.state.players[Q.index()].mana = [8; 6];
    play(&mut g, "Eidolon of Inspiration", None);
    settle(&mut g);
    for (id, n) in [(wizard, 2), (enemy, 1)] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), n);
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
}

#[test]
fn chimera_damages_then_scries_only_for_the_first_spell_during_the_opponents_turn() {
    for (active, early) in [(P, false), (Q, false), (Q, true)] {
        let mut g = scenario(active);
        if early {
            priority(&mut g, P);
            play(&mut g, "Riptide Turtle", None);
            settle(&mut g);
        }
        let id = put(&mut g, P, "Mischievous Chimera", Zone::Battlefield);
        assert!(g.keywords(id).contains(Keywords::FLYING));
        for i in 0..2 {
            priority(&mut g, P);
            let spell = play(&mut g, "Riptide Turtle", None);
            if active == Q && !early && i == 0 {
                let card = g.top_library_card(P).unwrap();
                passes(&mut g);
                assert_eq!(g.object_view(spell).zone, Zone::Stack);
                assert_eq!(g.state.players[Q.index()].life, 19);
                assert!(g.observe(Q).library_choice.is_none());
                assert_eq!(g.observe(P).library_choice.unwrap().remaining[0].id, card);
                branch(
                    &mut g,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Bottom,
                    },
                );
                assert_eq!(g.state.players[P.index()].library.first(), Some(&card));
            }
            settle(&mut g);
            assert_eq!(
                g.state.players[Q.index()].life,
                if active == Q && !early { 19 } else { 20 }
            );
        }
    }
}

#[test]
fn trawler_gets_power_per_draw_and_lifelink_uses_the_attack_draw_bonus() {
    let mut g = scenario(P);
    let trawler = put(&mut g, P, "Dream Trawler", Zone::Battlefield);
    assert!(
        g.keywords(trawler)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    play(&mut g, "Divination", None);
    flows::resolve(&mut g);
    assert_eq!(stats(&g, trawler), (5, 5));
    assert_eq!(g.hand_count(P), 2);
    flows::attack(&mut g, trawler);
    flows::resolve(&mut g);
    assert_eq!(stats(&g, trawler), (6, 5));
    assert_eq!(g.hand_count(P), 3);
    flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.state.players[P.index()].life, 26);
    assert_eq!(g.state.players[Q.index()].life, 14);
    g.finish_cleanup();
    assert_eq!(stats(&g, trawler), (3, 5));
}

#[test]
fn discarding_to_protect_trawler_is_legal_even_if_already_tapped() {
    let mut g = scenario(Q);
    let id = put(&mut g, P, "Dream Trawler", Zone::Battlefield);
    let spell = play(&mut g, "Murder", Some(Target::Card(id)));
    priority(&mut g, P);
    let activate = Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate.clone());
    let cost = put(&mut g, P, "Island", Zone::Hand);
    let foreign = put(&mut g, Q, "Shock", Zone::Hand);
    for tapped in [false, true] {
        let mut child = g.clone();
        child.state.objects[id as usize].tapped = tapped;
        branch(&mut child, activate.clone());
        reject(
            &mut child,
            Action::ChooseAdditionalCost {
                object: g.object_ref(foreign),
            },
        );
        pay_card(&mut child, cost);
        assert!(child.observe(Q).additional_cost.is_none());
        if matches!(child.state.pending, Pending::PayCosts { .. }) {
            pay(&mut child);
        }
        assert_eq!(child.object_view(cost).zone, Zone::Graveyard);
        assert_eq!(child.object_view(id).tapped, tapped);
        assert!(!child.keywords(id).contains(Keywords::HEXPROOF));
        settle(&mut child);
        assert!(child.on_battlefield(id) && child.object_view(id).tapped);
        assert!(child.keywords(id).contains(Keywords::HEXPROOF));
        assert_eq!(child.object_view(spell).zone, Zone::Graveyard);
        child.finish_cleanup();
        assert!(!child.keywords(id).contains(Keywords::HEXPROOF));
    }
}
