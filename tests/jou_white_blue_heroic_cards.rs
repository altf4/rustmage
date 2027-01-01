//! Heroic, inspired and the timing of casting and countering a spell.
use super::jou_white_blue_cards::{activate, end_turn, fork, pair, target};
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

#[test]
fn thaumaturge_needs_two_creature_targets_to_pay_for_frost_breath_with_one_blue() {
    let mut g = scenario(P);
    let wizard = put(&mut g, P, "Battlefield Thaumaturge", Zone::Battlefield);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Frost Breath", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    fork(&mut g, target(wizard));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(wizard));
    act(&mut g, target(creature));
    super::jou_white_blue_cards::finish(&mut g);
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 2);
    assert!(!g.keywords(wizard).contains(Keywords::HEXPROOF));
    pair(&mut g);
    assert!(g.keywords(wizard).contains(Keywords::HEXPROOF));
    assert!(!g.object_view(creature).tapped);
    let mut opposing = g.clone();
    let removal = put(&mut opposing, Q, "Shock", Zone::Hand);
    act(&mut opposing, Action::Pass);
    act(&mut opposing, Action::AnnounceCast { card: removal });
    reject(&mut opposing, target(wizard));
    settle(&mut g);
    assert!(g.object_view(creature).tapped && g.object_view(wizard).tapped);
    end_turn(&mut g);
    assert!(!g.keywords(wizard).contains(Keywords::HEXPROOF));

    let mut g = scenario(P);
    let wizard = put(&mut g, P, "Battlefield Thaumaturge", Zone::Battlefield);
    let sorcery = put(&mut g, P, "Rabid Bite", Zone::Hand);
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, Action::AnnounceCast { card: sorcery });
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    announce(&mut g, sorcery, &[Target::Card(wizard), Target::Card(foe)]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
}

#[test]
fn dawnbringer_gains_a_permanent_counter_before_the_spell_and_lifelinks() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Dawnbringer Charioteers", Zone::Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Zone::Hand);
    assert!(
        g.keywords(hero)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let mut opposing = g.clone();
    let other = put(&mut opposing, Q, "Giant Growth", Zone::Hand);
    act(&mut opposing, Action::Pass);
    cast(&mut opposing, other, Some(Target::Card(hero)));
    settle(&mut opposing);
    assert_eq!(opposing.counter_count(hero, CounterKind::PlusOne), 0);
    cast(&mut g, growth, Some(Target::Card(hero)));
    pair(&mut g);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, hero), (3, 5));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 8));
    super::jou_white_blue_cards::attackers(&mut g);
    act(&mut g, Action::Attack { card: hero });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    pair(&mut g);
    assert_eq!(g.state.players[P.index()].life, 26);
    assert_eq!(g.state.players[Q.index()].life, 14);
    end_turn(&mut g);
    assert_eq!(stats(&g, hero), (3, 5));
}

#[test]
fn sage_removes_even_the_remainder_and_counts_the_heroic_counter() {
    for (before, turns) in [(0, 0), (4, 1), (11, 2)] {
        let mut g = scenario(P);
        let sage = put(&mut g, P, "Sage of Hours", Zone::Battlefield);
        let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
        g.add_counter(sage, CounterKind::PlusOne, before);
        cast(&mut g, spell, Some(Target::Card(sage)));
        pair(&mut g);
        assert_eq!(g.counter_count(sage, CounterKind::PlusOne), before + 1);
        let action = Action::Activate {
            card: sage,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        fork(&mut g, action.clone());
        assert_eq!(g.counter_count(sage, CounterKind::PlusOne), 0);
        let mut zero = g.clone();
        act(&mut zero, action);
        pair(&mut zero);
        assert!(zero.observe(P).turn_schedule.is_none());
        g.move_object(sage, Zone::Graveyard);
        settle(&mut g);
        for _ in 0..turns {
            end_turn(&mut g);
            assert_eq!(g.state.active, P);
        }
        end_turn(&mut g);
        assert_eq!(g.state.active, Q);
    }
}

#[test]
fn iconoclast_needs_an_opposing_creature_that_is_also_an_enchantment() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Leonin Iconoclast", Zone::Battlefield);
    let friendly = put(&mut g, P, "Nyx-Fleece Ram", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Nyx-Fleece Ram", Zone::Battlefield);
    let ordinary = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, Q, "Thassa's Ire", Zone::Battlefield);
    let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(hero)));
    for id in [friendly, ordinary, enchantment] {
        reject(&mut g, target(id));
    }
    act(&mut g, target(enemy));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(enemy), P);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(enemy).zone, Zone::Battlefield);
    pair(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(stats(&g, hero), (3, 2));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 5));
}

#[test]
fn cavalry_chooses_an_enchantment_first_and_may_return_it_to_its_owner() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Triton Cavalry", Zone::Battlefield);
    let ram = put(&mut g, Q, "Nyx-Fleece Ram", Zone::Battlefield);
    g.change_controller(g.object_ref(ram), P);
    let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(hero)));
    reject(&mut g, target(hero));
    act(&mut g, target(ram));
    pair(&mut g);
    for accept in [false, true] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(
            branch.object_view(ram).zone,
            if accept {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(branch.object_view(ram).owner, Q);
        assert_eq!(stats(&branch, hero), (5, 7));
    }
}

#[test]
fn inspired_exchanges_an_artifact_for_a_matching_land_even_after_the_thief_leaves() {
    let mut g = scenario(P);
    let thief = put(&mut g, P, "Daring Thief", Zone::Battlefield);
    let ire = put(&mut g, P, "Thassa's Ire", Zone::Battlefield);
    let sword = put(&mut g, P, "Short Sword", Zone::Battlefield);
    let land = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    let other = put(&mut g, Q, "Forest", Zone::Battlefield);
    let own = put(&mut g, P, "Darksteel Citadel", Zone::Battlefield);
    g.state.objects[thief as usize].tapped = true;
    activate(&mut g, ire, Some(thief));
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert!(!g.object_view(thief).tapped);
    for invalid in [thief, ire, own] {
        reject(&mut g, target(invalid));
    }
    fork(&mut g, target(sword));
    reject(&mut g, target(other));
    fork(&mut g, target(land));
    let mut gone = g.clone();
    gone.move_object(land, Zone::Graveyard);
    pair(&mut gone);
    if gone
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut gone, Action::ChooseOptional { accept: true });
    }
    settle(&mut gone);
    assert_eq!(gone.object_view(sword).controller, P);
    g.move_object(thief, Zone::Graveyard);
    pair(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        fork(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        end_turn(&mut child);
        assert_eq!(
            child.object_view(land).controller,
            if accept { P } else { Q }
        );
        assert_eq!(
            child.object_view(sword).controller,
            if accept { Q } else { P }
        );
    }
}

#[test]
fn countermand_mills_the_controller_even_if_countering_is_impossible() {
    for (name, preempted, zone) in [
        ("Bear Cub", false, Zone::Graveyard),
        ("Carnage Tyrant", false, Zone::Battlefield),
        ("Bear Cub", true, Zone::Graveyard),
    ] {
        let mut g = scenario(Q);
        let creature = put(&mut g, Q, name, Zone::Hand);
        let counter = put(&mut g, P, "Countermand", Zone::Hand);
        let old = g.state.players[Q.index()].library.clone();
        cast(&mut g, creature, None);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(creature)));
        if preempted {
            let other = put(&mut g, P, "Essence Scatter", Zone::Hand);
            cast(&mut g, other, Some(Target::Spell(creature)));
        }
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, zone);
        assert_eq!(g.state.players[P.index()].library.len(), 8);
        let remaining = if preempted { 8 } else { 4 };
        assert_eq!(g.state.players[Q.index()].library.len(), remaining);
        for &card in &old[remaining..] {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
}
