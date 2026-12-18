//! Devotion is computed from live symbols. Triggered effects check it on resolution.
use super::a_constellation::{soldiers, target};
use super::a_creatures::{activation, cleanup, passes};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

#[test]
fn daxos_counts_white_in_each_zone_and_sees_others_die_with_him() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Nyxborn Courser", Zone::Battlefield);
    put(&mut g, p.other(), "Nyxborn Courser", Zone::Battlefield);
    let daxos = put(&mut g, p, "Daxos, Blessed by the Sun", Zone::Hand);
    assert_eq!(stats(&g, daxos), (2, 2));
    cast(&mut g, daxos, None);
    settle(&mut g);
    assert_eq!(stats(&g, daxos), (2, 4));
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
    let other = put(&mut g, p, "Nyxborn Courser", Zone::Hand);
    cast(&mut g, other, None);
    settle(&mut g);
    assert_eq!(stats(&g, daxos), (2, 6));
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 1);
    let wipe = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wipe, None);
    passes(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(daxos).zone, Zone::Graveyard);
    assert_eq!(stats(&g, daxos), (2, 0));
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 3);
}

#[test]
fn chimera_counts_symbols_while_giant_counts_enchantments() {
    let p = Player::P0;
    for (name, mana, body) in [
        ("Daybreak Chimera", [2, 0, 0, 0, 0, 1], (3, 3)),
        ("Brine Giant", [0, 1, 0, 0, 0, 5], (5, 6)),
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        put(&mut g, p, "Nyxborn Courser", Zone::Battlefield);
        put(&mut g, p, "Bear Cub", Zone::Battlefield);
        put(&mut g, p.other(), "Nyxborn Courser", Zone::Battlefield);
        g.state.players[p.index()].mana = mana;
        g.state.players[p.index()].mana[5] -= 1;
        reject(&mut g, Action::AnnounceCast { card });
        g.state.players[p.index()].mana = mana;
        cast(&mut g, card, None);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(stats(&g, card), body);
        assert_eq!(
            g.keywords(card).contains(Keywords::FLYING),
            name == "Daybreak Chimera"
        );
    }
}

#[test]
fn envoy_reduces_auras_and_naiad_reduces_only_off_turn_spells() {
    let p = Player::P1;
    for (name, off_turn, aura, generic) in [
        ("Transcendent Envoy", false, true, 0),
        ("Transcendent Envoy", true, false, 1),
        ("Naiad of Hidden Coves", false, false, 1),
        ("Naiad of Hidden Coves", true, false, 0),
        ("Naiad of Hidden Coves", true, true, 0),
    ] {
        let mut g = scenario(p);
        let reducer = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, reducer, None);
        settle(&mut g);
        assert_eq!(
            g.keywords(reducer).contains(Keywords::FLYING),
            name == "Transcendent Envoy"
        );
        if off_turn {
            cleanup(&mut g);
            act(&mut g, Action::Pass);
        }
        let spell = put(
            &mut g,
            p,
            if aura {
                "Indomitable Will"
            } else {
                "Riptide Turtle"
            },
            Zone::Hand,
        );
        g.state.players[p.index()].mana = if aura {
            [1, 0, 0, 0, 0, generic]
        } else {
            [0, 1, 0, 0, 0, generic]
        };
        cast(&mut g, spell, aura.then_some(Target::Card(reducer)));
        assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
        settle(&mut g);
        assert!(g.on_battlefield(spell));
    }
}

#[test]
fn heliod_puts_a_counter_per_life_gain_then_grants_another_creature_lifelink() {
    let p = Player::P1;
    let mut g = scenario(p);
    let god = put(&mut g, p, "Heliod, Sun-Crowned", Zone::Hand);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    for id in [god, ally] {
        let omen = put(&mut g, p, "Omen of the Sun", Zone::Hand);
        cast(&mut g, omen, None);
        passes(&mut g);
        passes(&mut g);
        reject(&mut g, target(foe));
        aim(&mut g, Target::Card(id));
        settle(&mut g);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert!(!g.is_creature(god));
    let provider = put(&mut g, p, "Nyxborn Courser", Zone::Battlefield);
    assert!(g.is_creature(god));
    assert_eq!(stats(&g, god), (6, 6));
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    branch(&mut g, activation(god, 0));
    reject(&mut g, target(god));
    aim(&mut g, Target::Card(foe));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert!(g.keywords(foe).contains(Keywords::LIFELINK));
    g.move_object(provider, Zone::Hand);
    assert!(!g.is_creature(god));
    cleanup(&mut g);
    assert!(!g.keywords(foe).contains(Keywords::LIFELINK));
}

#[test]
fn thassa_taps_another_creature_and_can_keep_a_borrowed_creature_through_exile() {
    let p = Player::P0;
    let mut g = scenario(p);
    let god = put(&mut g, p, "Thassa, Deep-Dwelling", Zone::Hand);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let stolen = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let old = g.object_ref(stolen);
    g.change_controller(old, p);
    g.tap_objects(&[stolen]);
    put(&mut g, p, "Nyxborn Seaguard", Zone::Battlefield);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    put(&mut g, p, "Nyxborn Seaguard", Zone::Battlefield);
    assert!(g.is_creature(god));
    assert_eq!(stats(&g, god), (6, 5));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 3];
    act(&mut g, activation(god, 0));
    reject(&mut g, target(god));
    aim(&mut g, Target::Card(foe));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
    let mut theirs = g.clone();
    theirs.state.active = p.other();
    theirs.begin_step(Step::End);
    theirs.prepare_triggers();
    assert_eq!(theirs.state.pending, Pending::Priority);
    assert!(theirs.state.stack.is_empty());
    g.begin_step(Step::End);
    g.prepare_triggers();
    reject(&mut g, target(god));
    reject(&mut g, target(foe));
    let mut skip = g.clone();
    branch(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(skip.object_ref(stolen), old);
    aim(&mut g, Target::Card(stolen));
    settle(&mut g);
    let result = g.object_view(stolen);
    assert_ne!(result.reference, old);
    assert_eq!(
        (result.controller, result.zone, result.tapped),
        (p, Zone::Battlefield, false)
    );
}

#[test]
fn hoplite_and_singer_count_live_devotion_on_resolution() {
    let p = Player::P1;
    let mut g = scenario(p);
    let white = put(&mut g, p, "Nyxborn Courser", Zone::Battlefield);
    let hoplite = put(&mut g, p, "Reverent Hoplite", Zone::Hand);
    cast(&mut g, hoplite, None);
    passes(&mut g);
    let mut fewer = g.clone();
    fewer.move_object(white, Zone::Hand);
    settle(&mut fewer);
    soldiers(&fewer, p, 1);
    settle(&mut g);
    soldiers(&g, p, 3);

    let mut g = scenario(p.other());
    let blue = put(&mut g, p, "Nyxborn Seaguard", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let singer = put(&mut g, p, "Threnody Singer", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, singer, None);
    passes(&mut g);
    assert!(g.keywords(singer).contains(Keywords::FLYING));
    reject(&mut g, target(blue));
    aim(&mut g, Target::Card(foe));
    let mut less = g.clone();
    less.move_object(blue, Zone::Hand);
    settle(&mut less);
    assert_eq!(stats(&less, foe), (1, 2));
    settle(&mut g);
    g.move_object(blue, Zone::Hand);
    assert_eq!(stats(&g, foe), (-1, 2));
    cleanup(&mut g);
    assert_eq!(stats(&g, foe), (2, 2));
}

#[test]
fn callaphe_grows_and_grants_each_permanent_one_tax_even_if_it_has_both_types() {
    let p = Player::P0;
    let mut g = scenario(p);
    let seaguard = put(&mut g, p, "Nyxborn Seaguard", Zone::Battlefield);
    let callaphe = put(&mut g, p, "Callaphe, Beloved of the Sea", Zone::Hand);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let enchant = put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
    assert_eq!(stats(&g, callaphe), (2, 3));
    cast(&mut g, callaphe, None);
    settle(&mut g);
    assert_eq!(stats(&g, callaphe), (5, 4));
    for (caster, victim, spell, mana) in [
        (p.other(), seaguard, "Shock", [0, 0, 0, 1, 0, 1]),
        (p.other(), callaphe, "Shock", [0, 0, 0, 1, 0, 1]),
        (p.other(), ally, "Shock", [0, 0, 0, 1, 0, 1]),
        (p.other(), enchant, "Disenchant", [1, 0, 0, 0, 0, 2]),
        (p.other(), foe, "Shock", [0, 0, 0, 1, 0, 0]),
        (p, ally, "Shock", [0, 0, 0, 1, 0, 0]),
    ] {
        let mut child = g.clone();
        if caster != p {
            act(&mut child, Action::Pass);
        }
        let spell = put(&mut child, caster, spell, Zone::Hand);
        child.state.players[caster.index()].mana = mana;
        cast(&mut child, spell, Some(Target::Card(victim)));
        assert_eq!(child.state.players[caster.index()].mana, [0; 6]);
        settle(&mut child);
    }
    g.move_object(seaguard, Zone::Hand);
    assert_eq!(stats(&g, callaphe), (3, 4));
}

#[test]
fn oracle_looks_privately_can_keep_one_or_none_and_wins_even_at_zero_equal_zero() {
    let p = Player::P0;
    for amount in [0usize, 2, 8] {
        let mut g = scenario(p);
        let oracle = put(&mut g, p, "Thassa's Oracle", Zone::Hand);
        for _ in 0..(amount / 2).saturating_sub(1usize) {
            put(&mut g, p, "Nyxborn Seaguard", Zone::Battlefield);
        }
        let library = g.state.players[p.index()].library.clone();
        cast(&mut g, oracle, None);
        passes(&mut g);
        if amount == 0 {
            g.move_object(oracle, Zone::Graveyard);
            for &id in &library {
                g.move_object(id, Zone::Hand);
            }
        }
        passes(&mut g);
        if amount > 0 {
            assert_eq!(
                g.observe(p).library_selection.unwrap().remaining.len(),
                amount
            );
            assert!(g.observe(p.other()).library_selection.is_none());
            reject(&mut g, Action::SelectLibrary { card: oracle });
            let mut skip = g.clone();
            branch(&mut skip, Action::FinishLibrarySelection);
            if amount == 2 {
                assert_eq!(
                    skip.state.players[p.index()].library.last(),
                    Some(&library[5])
                );
                assert_eq!(skip.outcome(), None);
            }
            branch(&mut g, Action::SelectLibrary { card: library[6] });
            if g.legal_actions().contains(&Action::FinishLibrarySelection) {
                act(&mut g, Action::FinishLibrarySelection);
            }
            let result = &g.state.players[p.index()].library;
            assert_eq!(result.last(), Some(&library[6]));
            if amount == 2 {
                assert_eq!(result[0], library[7]);
            }
        }
        assert_eq!(g.outcome(), (amount != 2).then_some(Outcome::Winner(p)));
    }
}

#[test]
fn envoy_discounts_a_disturbed_aura_and_giant_counts_both_that_aura_and_a_role_token() {
    let p = Player::P1;
    let mut g = scenario(p);
    let envoy = put(&mut g, p, "Transcendent Envoy", Zone::Battlefield);
    let spirit = put(&mut g, p, "Drogskol Infantry", Zone::Graveyard);
    let object = g.object_ref(spirit);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    branch(
        &mut g,
        Action::AnnounceDisturb {
            object,
            flash_surcharge: false,
        },
    );
    aim(&mut g, Target::Card(envoy));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.has_subtype(spirit, "Aura"));
    assert_eq!(stats(&g, envoy), (3, 4));

    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let rage = put(&mut g, p, "Monstrous Rage", Zone::Hand);
    cast(&mut g, rage, Some(Target::Card(envoy)));
    settle(&mut g);
    assert_eq!(super::a_constellation::tokens(&g, p, 5330).len(), 1);
    let giant = put(&mut g, p, "Brine Giant", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 3];
    cast(&mut g, giant, None);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert!(g.on_battlefield(giant));
}
