use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 196,198,225,228,229
#[test]
fn flashback_creates_the_printed_tokens_and_the_vampire_is_sacrificed_at_end_step() {
    let p = Player::P0;
    for (name, payment, subtype, amount, pt, keywords) in [
        (
            "Rise of the Ants",
            [0, 0, 0, 0, 2, 6],
            "Insect",
            2,
            (3, 3),
            Keywords::NONE,
        ),
        (
            "Shadowbeast Sighting",
            [0, 0, 0, 0, 1, 6],
            "Beast",
            1,
            (4, 4),
            Keywords::NONE,
        ),
        (
            "Join the Dance",
            [1, 0, 0, 0, 1, 3],
            "Human",
            2,
            (1, 1),
            Keywords::NONE,
        ),
        (
            "Ghoulcaller's Harvest",
            [0, 0, 1, 0, 1, 3],
            "Zombie",
            2,
            (2, 2),
            Keywords::DECAYED,
        ),
        (
            "Hungry for More",
            [0, 0, 1, 1, 0, 1],
            "Vampire",
            1,
            (3, 1),
            Keywords::TRAMPLE
                .union(Keywords::HASTE)
                .union(Keywords::LIFELINK),
        ),
    ] {
        let mut g = scenario(p);
        for _ in 0..3 {
            put(&mut g, p, "Bear Cub", Zone::Graveyard);
        }
        put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
        let spell = put(&mut g, p, name, Zone::Graveyard);
        flashback(&mut g, spell, &[], payment);
        finish(&mut g);
        let created = tokens(&g, p, subtype);
        assert_eq!(created.len(), amount);
        for &id in &created {
            assert_eq!(stats(&g, id), pt);
            assert!(g.keywords(id).contains(keywords));
        }
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_eq!(
            g.state.players[p.index()].life,
            if subtype == "Insect" { 22 } else { 20 }
        );
        step(&mut g, Step::End);
        finish(&mut g);
        assert_eq!(
            tokens(&g, p, subtype).len(),
            if subtype == "Vampire" { 0 } else { amount }
        );
    }
}

// MID 214,224
#[test]
fn galvanic_iteration_copies_the_power_paid_to_corpse_cobble() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Galvanic Iteration", Zone::Graveyard);
    flashback(&mut g, spell, &[], [0, 1, 0, 1, 0, 1]);
    finish(&mut g);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let cobble = put(&mut g, p, "Corpse Cobble", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: cobble });
    for id in [bear, giant] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    act(&mut g, Action::FinishAdditionalCostGroup);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 1, 0, 0, 3],
        },
    );
    finish(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    let copies = tokens(&g, p, "Zombie");
    assert_eq!(copies.len(), 2);
    for id in copies {
        assert_eq!(stats(&g, id), (5, 5));
        assert!(g.keywords(id).contains(Keywords::MENACE));
    }
}

// MID 236
#[test]
fn overlapping_harmony_triggers_draw_for_each_controlled_entry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rite = cast_card(&mut g, "Rite of Harmony", None);
    finish(&mut g);
    flashback(&mut g, rite, &[], [1, 0, 0, 0, 1, 2]);
    finish(&mut g);
    let size = g.state.players[p.index()].cards_drawn_this_turn;
    enter(&mut g, "Join the Dance");
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, size + 4);
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    let island = put(&mut g, p, "Island", Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, Action::TapMana { card: island });
    let drawn = g.state.players[p.index()].cards_drawn_this_turn;
    enter(&mut g, "Spectral Sailor");
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, drawn);
}

// MID 195,237
#[test]
fn return_to_nature_checks_its_mode_and_oblivion_exiles_for_a_nonland_sacrifice() {
    let p = Player::P1;
    let mut g = scenario(p);
    let relic = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Howling Moon", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let spell = put(&mut g, p, "Return to Nature", Zone::Hand);
    for (mode, id, dest) in [
        (0, relic, Zone::Graveyard),
        (1, aura, Zone::Graveyard),
        (2, land, Zone::Exile),
    ] {
        let mut b = g.clone();
        act(&mut b, Action::AnnounceCast { card: spell });
        act(&mut b, Action::ChooseMode { mode });
        act(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        pay(&mut b);
        finish(&mut b);
        assert_eq!(b.object_view(id).zone, dest);
    }
    let rite = put(&mut g, p, "Rite of Oblivion", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: rite });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(aura),
        },
    );
    let object = g.object_ref(relic);
    act(&mut g, Action::ChooseAdditionalCost { object });
    act(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 1, 0, 0, 2],
        },
    );
    assert_eq!(g.object_view(relic).zone, Zone::Graveyard);
    finish(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Exile);
}

// MID 220,247
#[test]
fn creature_deaths_reduce_rebirth_and_moonrise_only_changes_designation_with_a_legal_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast_card(&mut g, "Murder", Some(Target::Card(bear)));
    finish(&mut g);
    let rebirth = put(&mut g, p, "Diregraf Rebirth", Zone::Graveyard);
    flashback(&mut g, rebirth, &[bear], [0, 0, 1, 0, 1, 4]);
    finish(&mut g);
    assert!(g.on_battlefield(bear));
    g.state.players[p.index()].mana = [8; 6];
    let moon = put(&mut g, p, "Unnatural Moonrise", Zone::Graveyard);
    flashback(&mut g, moon, &[bear], [0, 0, 0, 1, 1, 2]);
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Hand);
    finish(&mut stale);
    assert_eq!(stale.observe(p).day_night, None);
    finish(&mut g);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    assert_eq!(stats(&g, bear), (3, 2));
    assert!(g.keywords(bear).contains(Keywords::TRAMPLE));
    let hand = g.state.players[p.index()].cards_drawn_this_turn;
    attackers(&mut g, &[bear]);
    resolve_one(&mut g);
    act(&mut g, Action::FinishBlockers);
    resolve_one(&mut g);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, hand + 1);
}
