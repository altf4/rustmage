use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 177,206
#[test]
fn blob_and_its_ooze_follow_the_owners_graveyard_and_growth_samples_each_combat() {
    let p = Player::P0;
    let mut g = scenario(p);
    let instant = put(&mut g, p, "Shock", Zone::Graveyard);
    put(&mut g, p, "Forest", Zone::Graveyard);
    put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let blob = enter(&mut g, "Consuming Blob");
    assert_eq!(stats(&g, blob), (2, 3));
    step(&mut g, Step::End);
    finish(&mut g);
    let ooze = tokens(&g, p, "Ooze")[0];
    assert_eq!(stats(&g, ooze), (2, 3));
    g.move_object(instant, Zone::Exile);
    for id in [blob, ooze] {
        assert_eq!(stats(&g, id), (1, 2));
    }
    put(&mut g, p, "Unnatural Growth", Zone::Battlefield);
    g.state.active = p.other();
    step(&mut g, Step::BeginCombat);
    finish(&mut g);
    for id in [blob, ooze] {
        assert_eq!(stats(&g, id), (2, 4));
    }
}

// MID 181,-181,185
#[test]
fn sprout_mills_a_third_creature_and_hulk_exiles_only_the_chosen_card_before_growing() {
    let p = Player::P1;
    let mut g = scenario(p);
    let fungus = put(&mut g, p, "Deathbonnet Sprout", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, p, "Bear Cub", Zone::Graveyard);
    }
    let third = put(&mut g, p, "Hill Giant", Zone::Library);
    step(&mut g, Step::Upkeep);
    finish(&mut g);
    assert_eq!(g.object_view(third).zone, Zone::Graveyard);
    assert_eq!(g.object_view(fungus).name, "Deathbonnet Hulk");
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let rival = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    for (id, expected) in [(land, 0), (rival, 1)] {
        let mut b = g.clone();
        let object = b.object_ref(id);
        step(&mut b, Step::Upkeep);
        select(&mut b, Action::SelectResolutionExile { object });
        finish(&mut b);
        assert_eq!(b.object_view(id).zone, Zone::Exile);
        assert_eq!(b.counter_count(fungus, CounterKind::PlusOne), expected);
    }
    g.state.step = Step::Main1;
    let forest = put(&mut g, p, "Forest", Zone::Library);
    let old = g.object_ref(land);
    cast_card(&mut g, "Eccentric Farmer", None);
    select(&mut g, Action::SelectGraveyardReturn { object: old });
    finish(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
}

#[test]
fn willow_geist_sees_one_graveyard_shuffle_even_when_several_cards_leave() {
    let p = Player::P0;
    for name in ["Feldon's Cane", "Enhanced Surveillance", "Clear the Mind"] {
        let mut g = scenario(p);
        let geist = put(&mut g, p, "Willow Geist", Zone::Battlefield);
        let cards = ["Bear Cub", "Opt", "Island"].map(|card| put(&mut g, p, card, Zone::Graveyard));
        let other = put(&mut g, p.other(), "Forest", Zone::Graveyard);
        if name == "Clear the Mind" {
            cast_card(&mut g, name, Some(Target::Player(p)));
        } else {
            let source = put(&mut g, p, name, Zone::Battlefield);
            activate(&mut g, source, 0);
        }
        finish(&mut g);
        for id in cards {
            assert!(
                matches!(g.object_view(id).zone, Zone::Library | Zone::Hand),
                "{name}"
            );
        }
        assert_eq!(g.object_view(other).zone, Zone::Graveyard);
        assert_eq!(g.counter_count(geist, CounterKind::PlusOne), 1, "{name}");
    }
}

// MID 207,212,226
#[test]
fn grave_departures_pump_willow_and_deaths_produce_ghoul_entry_counters_before_tribal_bonuses() {
    let p = Player::P0;
    let mut g = scenario(p);
    let geist = put(&mut g, p, "Willow Geist", Zone::Battlefield);
    let card = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    cast_card(&mut g, "Dryad's Revival", Some(Target::Card(card)));
    finish(&mut g);
    assert_eq!(stats(&g, geist), (2, 2));
    assert!(g.keywords(geist).contains(Keywords::TRAMPLE));
    cast_card(&mut g, "Murder", Some(Target::Card(geist)));
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let skaab = put(&mut g, p, "Bladestitched Skaab", Zone::Battlefield);
    let ghoul = enter(&mut g, "Grizzly Ghoul");
    assert_eq!(g.counter_count(ghoul, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, ghoul), (6, 4));
    assert_eq!(stats(&g, skaab), (2, 3));
    assert!(g.keywords(ghoul).contains(Keywords::TRAMPLE));
}

// MID 223,235
#[test]
fn rem_changes_damage_from_spells_and_florian_looks_at_the_opponents_life_lost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rem = put(&mut g, p, "Rem Karolus, Stalwart Slayer", Zone::Battlefield);
    let florian = put(&mut g, p, "Florian, Voldaren Scion", Zone::Battlefield);
    assert!(
        g.keywords(rem)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert!(g.keywords(florian).contains(Keywords::FIRST_STRIKE));
    for tgt in [
        Target::Card(florian),
        Target::Player(p),
        Target::Player(p.other()),
    ] {
        cast_card(&mut g, "Shock", Some(tgt));
        finish(&mut g);
    }
    assert_eq!(g.object_view(florian).damage, 0);
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    let library = put(&mut g, p, "Island", Zone::Library);
    step(&mut g, Step::Main2);
    select(&mut g, Action::SelectLibrary { card: library });
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    assert_eq!(g.object_view(library).zone, Zone::Exile);
    act(&mut g, Action::PlayLand { card: library });
    assert!(g.on_battlefield(library));
}

// MID 243,244,248
#[test]
fn day_changes_put_counters_on_vadrik_and_cavaliers_target_and_discounts_apply_to_real_spells() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vadrik = enter(&mut g, "Vadrik, Astral Archmage");
    let cav = enter(&mut g, "Sunrise Cavalier");
    let skreelix = put(&mut g, p, "Storm Skreelix", Zone::Battlefield);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert_eq!(g.counter_count(vadrik, CounterKind::PlusOne), 0);
    assert!(
        g.keywords(cav)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    g.become_day_night(DayNight::Night);
    g.prepare_triggers();
    select(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(cav),
        },
    );
    finish(&mut g);
    assert_eq!(g.counter_count(vadrik, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(cav, CounterKind::PlusOne), 1);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let target = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let bolt = put(&mut g, p, "Scorching Dragonfire", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Card(target)));
    finish(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
    assert_eq!(stats(&g, skreelix), (4, 4));
    g.finish_cleanup();
    assert_eq!(stats(&g, skreelix), (2, 4));
}
