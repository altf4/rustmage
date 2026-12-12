use crate::support::*;
use rustmage_core::{cards::*, engine::*};

mod equipment;
mod lands;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn choose_card(g: &mut Game, id: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, None);
    pair(g);
    id
}
fn finish_payment(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn card_count(g: &Game, p: Player, name: &str, zone: Zone) -> usize {
    let card = Card::from_name(name).unwrap();
    g.state
        .objects
        .iter()
        .filter(|o| o.zone == zone && o.controller == p && o.card == card)
        .count()
}

#[test]
fn vehicles_crew_for_their_printed_cost_and_use_their_printed_combat_abilities() {
    for (name, slot, minimum, pt, keywords) in [
        ("Brute Suit", 0, 1, (4, 3), Keywords::VIGILANCE),
        (
            "High-Speed Hoverbike",
            0,
            1,
            (2, 2),
            Keywords::FLASH.union(Keywords::FLYING),
        ),
        ("Mechtitan Core", 1, 2, (2, 4), Keywords::NONE),
        ("Reckoner Bankbuster", 1, 3, (4, 4), Keywords::NONE),
        ("Surgehacker Mech", 0, 4, (5, 5), Keywords::MENACE),
        (
            "Thundersteel Colossus",
            0,
            2,
            (7, 7),
            Keywords::TRAMPLE.union(Keywords::HASTE),
        ),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let v = put(&mut g, p, name, Zone::Battlefield);
        reject(&mut g, activation(v, slot));
        let pilot = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        for _ in 1..minimum {
            g.add_counter(pilot, CounterKind::PlusOne, 1);
        }
        act(&mut g, activation(v, slot));
        let r = g.object_ref(pilot);
        act(&mut g, Action::ChooseCrewer { object: r });
        act(&mut g, Action::FinishCrew);
        assert!(!g.is_creature(v));
        settle(&mut g);
        assert_eq!(stats(&g, v), pt, "{name}");
        assert_eq!(g.keywords(v), keywords);
        assert!(g.object_view(pilot).tapped);
    }
}

#[test]
fn entering_and_leaving_artifacts_gain_life_draw_and_create_the_printed_spirit() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mender = enter(&mut g, p, "Circuit Mender");
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let draws = g.hand_count(p);
    g.move_object(mender, Zone::Hand);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.hand_count(p), draws + 2);
    let decoy = put(&mut g, p, "Papercraft Decoy", Zone::Battlefield);
    g.move_object(decoy, Zone::Hand);
    g.prepare_triggers();
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    assert_eq!(g.hand_count(p), decline.hand_count(p) + 1);
    let source = enter(&mut g, p, "Searchlight Companion");
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    assert_eq!(
        card_count(&g, p, "@token/neo-colorless-spirit", Zone::Battlefield),
        1
    );
}

#[test]
fn two_optional_artifact_searches_obey_their_distinct_library_filters() {
    for (name, find, wrong) in [
        ("Ecologist's Terrarium", "Forest", "Grizzly Bears"),
        ("Shrine Steward", "Pacifism", "Doubling Season"),
        ("Shrine Steward", "Go-Shintai of Ancient Wars", "Island"),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let good = put(&mut g, p, find, Zone::Library);
        let bad = put(&mut g, p, wrong, Zone::Library);
        let source = enter(&mut g, p, name);
        pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::ChooseOptional { accept: false });
        assert_eq!(skip.object_view(good).zone, Zone::Library);
        act(&mut g, Action::ChooseOptional { accept: true });
        reject(&mut g, Action::ChooseSearch { card: bad });
        act(&mut g, Action::ChooseSearch { card: good });
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(g.object_view(good).zone, Zone::Hand);
        if name == "Ecologist's Terrarium" {
            let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
            act(&mut g, activation(source, 0));
            choose_card(&mut g, creature);
            finish_payment(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(source).zone, Zone::Graveyard);
            assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 1);
        }
    }
}

#[test]
fn two_vehicles_distinguish_optional_tap_and_damage_counted_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    enter(&mut g, p, "High-Speed Hoverbike");
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    settle(&mut zero);
    assert!(!zero.object_view(target).tapped);
    choose_card(&mut g, target);
    settle(&mut g);
    assert!(g.object_view(target).tapped);
    let source = enter(&mut g, p, "Surgehacker Mech");
    choose_card(&mut g, target);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(target).damage, 2);
}

#[test]
fn iron_apprentice_transfers_its_entry_and_charge_counters_only_to_a_friendly_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = enter(&mut g, p, "Iron Apprentice");
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    g.add_counter(source, CounterKind::Charge, 3);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_card(&mut g, host);
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::Charge), 3);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
}

#[test]
fn permanent_counts_control_power_costs_and_untapped_hexproof() {
    let p = Player::P1;
    let mut g = scenario(p);
    let trash = put(&mut g, p, "Runaway Trash-Bot", Zone::Battlefield);
    let artifact = put(&mut g, p, "Circuit Mender", Zone::Graveyard);
    put(&mut g, p, "Pacifism", Zone::Graveyard);
    put(&mut g, p.other(), "Pacifism", Zone::Graveyard);
    assert_eq!(stats(&g, trash), (2, 4));
    g.move_object(artifact, Zone::Exile);
    assert_eq!(stats(&g, trash), (1, 4));
    assert!(g.keywords(trash).contains(Keywords::TRAMPLE));
    let guide = enter(&mut g, p, "Towashi Guide-Bot");
    choose_card(&mut g, trash);
    settle(&mut g);
    assert_eq!(g.counter_count(trash, CounterKind::PlusOne), 1);
    g.state.objects[guide as usize].summoning_sick = false;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activation(guide, 0));
    finish_payment(&mut g);
    let hand = g.hand_count(p);
    settle(&mut g);
    assert_eq!(g.hand_count(p), hand + 1);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 7];
    let sky = enter(&mut g, p, "Walking Skyscraper");
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(
        g.keywords(sky)
            .contains(Keywords::HEXPROOF.union(Keywords::TRAMPLE))
    );
    g.tap_objects_as(p, &[sky]);
    assert!(!g.keywords(sky).contains(Keywords::HEXPROOF));
}

#[test]
fn soulrippers_attack_can_decline_or_sacrifice_another_creature_for_the_printed_bonus() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "Mukotai Soulripper", Zone::Battlefield);
    let pilot = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activation(vehicle, 0));
    let object = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    g.begin_step(Step::BeginCombat);
    pair(&mut g);
    act(&mut g, Action::Attack { card: vehicle });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    for id in [vehicle, foe] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let mut skipped = g.clone();
    act(&mut skipped, Action::DeclineEffectPayment);
    settle(&mut skipped);
    assert!(skipped.on_battlefield(pilot));
    assert!(!skipped.keywords(vehicle).contains(Keywords::MENACE));
    assert_eq!(skipped.counter_count(vehicle, CounterKind::PlusOne), 0);
    let object = g.object_ref(pilot);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(pilot).zone, Zone::Graveyard);
    assert_eq!(stats(&g, vehicle), (5, 4));
    assert!(g.keywords(vehicle).contains(Keywords::MENACE));
    g.finish_cleanup();
    assert!(!g.keywords(vehicle).contains(Keywords::MENACE));
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 1);
}
