//! Named battlefield abilities, attack triggers and artifact options.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
#[path = "bro_cards_wu_play/mod.rs"]
mod play;
use play::*;
#[test]
fn trenches_and_static_net_exile_only_until_their_sources_leave() {
    let p = Player::P1;
    for name in ["In the Trenches", "Static Net"] {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
        let source = spell(&mut g, p, name, None);
        if name == "Static Net" {
            pause(
                &mut g,
                |a| matches!(a,Action::ChooseTarget{target:Target::Card(id)} if *id==enemy),
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
        } else {
            settle(&mut g);
            assert_eq!(stats(&g, ally), (3, 3));
            activate(&mut g, source, 0, Some(Target::Card(enemy)));
        }
        finish(&mut g);
        assert_eq!(g.object_view(enemy).zone, Zone::Exile);
        if name == "Static Net" {
            assert_eq!(g.state.players[p.index()].life, 22);
            assert_eq!(tokens(&g, 6972).len(), 1);
        } else {
            assert!(!can(&g, source, 0));
        }
        g.move_object(source, Zone::Graveyard);
        g.prepare_triggers();
        finish(&mut g);
        assert_eq!(g.object_view(enemy).zone, Zone::Battlefield);
        assert_eq!(stats(&g, ally), (2, 2));
    }
}
#[test]
fn military_prison_and_take_flight_modify_the_actual_attached_creature() {
    let p = Player::P0;
    for name in ["Military Discipline", "Prison Sentence", "Take Flight"] {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Air Marshal", Zone::Battlefield);
        let aura = spell(&mut g, p, name, Some(Target::Card(ally)));
        finish(&mut g);
        match name {
            "Military Discipline" => {
                assert_eq!(stats(&g, ally), (3, 1));
                assert!(g.keywords(ally).contains(Keywords::FIRST_STRIKE));
                g.finish_cleanup();
                assert!(!g.keywords(ally).contains(Keywords::FIRST_STRIKE));
            }
            "Prison Sentence" => {
                reject(&mut g, activation(ally, 0));
                g.state.step = Step::Attackers;
                g.state.pending = Pending::Attackers;
                reject(&mut g, Action::Attack { card: ally });
            }
            _ => {
                assert!(g.keywords(ally).contains(Keywords::FLYING));
                assert_eq!(stats(&g, ally), (3, 1));
                attack(&mut g, ally);
                finish(&mut g);
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
            }
        }
        g.move_object(aura, Zone::Graveyard);
        assert_eq!(stats(&g, ally), (2, 1));
    }
}
#[test]
fn soldier_attacks_create_exact_counts_and_may_tap_summoning_sick_soldiers() {
    let p = Player::P0;
    for name in [
        "Myrel, Shield of Argive",
        "Skystrike Officer",
        "Yotian Frontliner",
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let ally = put(&mut g, p, "Yotian Medic", Zone::Battlefield);
        put(&mut g, p, "Air Marshal", Zone::Battlefield);
        if name == "Myrel, Shield of Argive" {
            let enemy = put(&mut g, p.other(), "Shock", Zone::Hand);
            g.state.priority = p.other();
            reject(&mut g, Action::AnnounceCast { card: enemy });
            g.state.priority = p;
        }
        attack(&mut g, source);
        if name == "Yotian Frontliner" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(ally),
                },
            );
            finish(&mut g);
            assert_eq!(stats(&g, ally), (2, 5));
            continue;
        }
        finish(&mut g);
        let soldiers = tokens(&g, 6973);
        assert_eq!(
            soldiers.len(),
            if name == "Skystrike Officer" { 1 } else { 3 }
        );
        if name == "Skystrike Officer" {
            act(&mut g, activation(source, 0));
            for id in [ally, soldiers[0]] {
                additional(&mut g, id);
            }
            choose(&mut g, |a| matches!(a, Action::ChooseAdditionalCost { .. }));
            finish_payment(&mut g);
            finish(&mut g);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
}
#[test]
fn platoon_and_cohort_unearthed_artifacts_keep_their_printed_abilities() {
    let p = Player::P1;
    for (name, index) in [
        ("Platoon Dispenser", 1),
        ("Scrapwork Cohort", 0),
        ("Combat Courier", 1),
        ("Yotian Frontliner", 0),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Graveyard);
        activate(&mut g, id, index, None);
        finish(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert!(g.keywords(id).contains(Keywords::HASTE));
        match name {
            "Platoon Dispenser" => {
                activate(&mut g, id, 0, None);
                finish(&mut g);
                assert_eq!(tokens(&g, 6973).len(), 1);
                put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
                upkeep(&mut g, Step::End);
                finish(&mut g);
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
            }
            "Scrapwork Cohort" => assert_eq!(tokens(&g, 6973).len(), 1),
            "Combat Courier" => {
                activate(&mut g, id, 0, None);
                finish(&mut g);
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
                assert_eq!(g.object_view(id).zone, Zone::Exile);
            }
            _ => {}
        }
        if g.object_view(id).zone == Zone::Battlefield {
            g.move_object(id, Zone::Hand);
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
    }
}
#[test]
fn veteran_powerblade_charges_soldiers_less_and_air_marshal_can_grant_an_enemy_flying() {
    let p = Player::P1;
    let mut g = scenario(p);
    let sword = put(&mut g, p, "Veteran's Powerblade", Zone::Battlefield);
    let soldier = put(&mut g, p, "Yotian Medic", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Yotian Medic", Zone::Battlefield);
    act(&mut g, activation(sword, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(soldier),
        },
    );
    finish_payment(&mut g);
    finish(&mut g);
    assert_eq!(stats(&g, soldier), (3, 4));
    activate(&mut g, sword, 1, Some(Target::Card(other)));
    finish(&mut g);
    assert_eq!(stats(&g, other), (4, 2));
    let marshal = put(&mut g, p, "Air Marshal", Zone::Battlefield);
    activate(&mut g, marshal, 0, Some(Target::Card(foe)));
    finish(&mut g);
    assert!(g.keywords(foe).contains(Keywords::FLYING));
}
#[test]
fn animated_artifacts_and_blue_creatures_change_stats_under_the_printed_conditions() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let aura = spell(
        &mut g,
        p,
        "Mightstone's Animation",
        Some(Target::Card(gear)),
    );
    finish(&mut g);
    assert_eq!(stats(&g, gear), (4, 4));
    assert_eq!(g.object_view(gear).kinds & 17, 17);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(g.object_view(gear).kinds & 1, 0);
    let wall = put(&mut g, p, "Coastal Bulwark", Zone::Battlefield);
    assert_eq!(stats(&g, wall), (1, 3));
    put(&mut g, p, "Island", Zone::Battlefield);
    assert_eq!(stats(&g, wall), (3, 3));
    activate(&mut g, wall, 0, None);
    pause(&mut g, |a| matches!(a, Action::ArrangeLibrary { .. }));
    assert!(g.observe(p).library_choice.unwrap().surveil);
    finish(&mut g);
    let agent = put(&mut g, p, "Retrieval Agent", Zone::Battlefield);
    activate(&mut g, agent, 0, None);
    finish(&mut g);
    assert_eq!(stats(&g, agent), (3, 4));
}
#[test]
fn koilos_roc_wing_commando_and_zephyr_sentinel_gain_their_distinct_flying_benefits() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wing = put(&mut g, p, "Wing Commando", Zone::Battlefield);
    let roc = spell(&mut g, p, "Koilos Roc", None);
    finish(&mut g);
    assert!(
        g.keywords(roc)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    assert_eq!(tokens(&g, 6972).len(), 1);
    spell(&mut g, p, "Short Bow", None);
    finish(&mut g);
    assert_eq!(stats(&g, wing), (3, 3));
    let soldier = put(&mut g, p, "Yotian Medic", Zone::Battlefield);
    let sentinel = spell(&mut g, p, "Zephyr Sentinel", None);
    pause(&mut g, |a| matches!(a, Action::ChooseTarget { .. }));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(soldier),
        },
    );
    finish(&mut g);
    assert_eq!(g.object_view(soldier).zone, Zone::Hand);
    assert_eq!(g.counter_count(sentinel, CounterKind::PlusOne), 1);
}
