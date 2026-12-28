//! Attack counts, ordered counter placement, resolution costs and threshold.
use crate::flows::{TREASURE, advance, attack, choose_targets, resolve, start_step, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pay_objects(g: &mut Game, ids: &[CardId]) {
    for &id in ids {
        let object = g.object_ref(id);
        act(g, Action::ChooseAdditionalCost { object });
    }
    act(g, Action::PayResolutionMana { payment: [0; 6] });
}

#[test]
fn behemoth_uses_affinity_then_returns_at_end_of_combat() {
    let mut g = scenario(P);
    put(&mut g, P, "Ornithopter", Zone::Battlefield);
    put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let card = put(&mut g, P, "Quicksilver Behemoth", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 4],
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 5],
        },
    );
    resolve(&mut g);
    g.state.objects[card as usize].summoning_sick = false;
    attack(&mut g, card);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert!(g.on_battlefield(card));
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn tribal_attackers_count_other_attackers_on_resolution() {
    for (name, p, t, delta) in [
        ("Aurochs", 2, 3, 0),
        ("Bull Aurochs", 2, 1, 0),
        ("Aurochs Herd", 4, 4, 0),
        ("Cenn's Heir", 1, 1, 1),
    ] {
        let mut g = scenario(P);
        let main = put(&mut g, P, name, Zone::Battlefield);
        let ally = put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
        let unrelated = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in [main, ally, unrelated] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        let mut single = g.clone();
        single.move_object(ally, Zone::Hand);
        resolve(&mut single);
        assert_eq!(stats(&single, main), (p, t), "{name}");
        resolve(&mut g);
        assert_eq!(stats(&g, main), (p + 1, t + delta), "{name}");
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Bull Aurochs", Zone::Library);
    let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
    play(&mut g, "Aurochs Herd");
    pass_pair(&mut g);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn avenging_druid_can_stop_at_the_first_land() {
    let mut g = scenario(P);
    let below = put(&mut g, P, "Bear Cub", Zone::Library);
    let card = put(&mut g, P, "Island", Zone::Library);
    let above = put(&mut g, P, "Bear Cub", Zone::Library);
    let id = put(&mut g, P, "Avenging Druid", Zone::Battlefield);
    attack(&mut g, id);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    pass_pair(&mut g);
    let mut skipped = g.clone();
    act(&mut skipped, Action::ChooseOptional { accept: false });
    assert_eq!(
        skipped.state.players[P.index()].library.last(),
        Some(&above)
    );
    act(&mut g, Action::ChooseOptional { accept: true });
    if g.legal_actions().contains(&Action::SelectLibrary { card }) {
        act(&mut g, Action::SelectLibrary { card });
    }
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    resolve(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.object_view(above).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].library.last(), Some(&below));
}

#[test]
fn elephants_ask_for_forests_in_distinct_ways() {
    for (name, count, destination) in [
        ("Rogue Elephant", 1, Zone::Graveyard),
        ("Bull Elephant", 2, Zone::Hand),
    ] {
        let mut g = scenario(P);
        let wrong = put(&mut g, P, "Island", Zone::Battlefield);
        let forests = [
            put(&mut g, P, "Forest", Zone::Battlefield),
            put(&mut g, P, "Forest", Zone::Battlefield),
        ];
        let body = play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        resolve(&mut declined);
        assert_eq!(declined.object_view(body).zone, Zone::Graveyard);
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        pay_objects(&mut g, &forests[..count]);
        resolve(&mut g);
        assert!(g.on_battlefield(body));
        for id in &forests[..count] {
            assert_eq!(g.object_view(*id).zone, destination);
        }
    }
}

#[test]
fn sage_checks_threshold_on_entry() {
    for count in [6, 7] {
        let mut g = scenario(P);
        let mut grave = Vec::new();
        for _ in 0..count {
            grave.push(put(&mut g, P, "Island", Zone::Graveyard));
        }
        play(&mut g, "Cephalid Sage");
        pass_pair(&mut g);
        g.move_object(grave[0], Zone::Exile);
        triggered(&mut g, &[]);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if count == 7 { 3 } else { 0 }
        );
        assert_eq!(g.hand_count(P), if count == 7 { 1 } else { 0 });
    }
}

#[test]
fn contract_hero_can_sacrifice_or_discard() {
    let mut g = scenario(P);
    let hand = put(&mut g, P, "Island", Zone::Hand);
    let id = play(&mut g, "Contract Hero");
    resolve(&mut g);
    let treasure = tokens(&g, P, TREASURE)[0];
    g.state.objects[id as usize].summoning_sick = false;
    attack(&mut g, id);
    pass_pair(&mut g);
    for (index, object, other) in [(0, treasure, hand), (1, hand, treasure)] {
        let mut paid = g.clone();
        act(&mut paid, Action::ChooseResolutionCost { index });
        pay_objects(&mut paid, &[object]);
        resolve(&mut paid);
        assert_eq!(stats(&paid, id), (4, 3));
        assert!(!paid.on_battlefield(object));
        assert_eq!(paid.object_view(other).zone, g.object_view(other).zone);
        if index == 1 {
            assert_eq!(paid.object_view(object).zone, Zone::Graveyard);
        }
    }
    act(&mut g, Action::DeclineResolutionMana);
    resolve(&mut g);
    assert_eq!(stats(&g, id), (2, 3));
}

#[test]
fn anurid_can_sacrifice_a_land_to_reach_threshold() {
    let mut g = scenario(P);
    for _ in 0..6 {
        put(&mut g, P, "Island", Zone::Graveyard);
    }
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let id = play(&mut g, "Excavating Anurid");
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(stats(&g, id), (4, 4));
    pay_objects(&mut g, &[forest]);
    resolve(&mut g);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&g, id), (5, 5));
    assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    g.move_object(forest, Zone::Hand);
    assert_eq!(stats(&g, id), (4, 4));
    assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
}

#[test]
fn stalwart_only_blinks_a_controlled_nonwarrior() {
    let mut g = scenario(P);
    let wrong = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let before = g.object_ref(bear);
    let warrior = play(&mut g, "Icewind Stalwart");
    pass_pair(&mut g);
    for id in [wrong, warrior] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    resolve(&mut skip);
    assert_eq!(skip.object_ref(bear), before);
    triggered(&mut g, &[Target::Card(bear)]);
    assert!(g.on_battlefield(bear));
    assert_ne!(g.object_ref(bear), before);
}

#[test]
fn hobbit_targets_only_after_paying_for_the_trigger() {
    let mut g = scenario(P);
    let food = put(&mut g, P, "Gingerbrute", Zone::Battlefield);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let id = put(&mut g, P, "Nimble Hobbit", Zone::Battlefield);
    attack(&mut g, id);
    let price = [1, 0, 0, 0, 0, 2];
    g.state.players[P.index()].mana = price;
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    for index in [0, 1] {
        let mut paid = g.clone();
        act(&mut paid, Action::ChooseResolutionCost { index });
        if index == 0 {
            pay_objects(&mut paid, &[food]);
        } else {
            act(&mut paid, Action::PayResolutionMana { payment: price });
        }
        reject(
            &mut paid,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        triggered(&mut paid, &[Target::Card(target)]);
        assert_eq!(paid.on_battlefield(food), index == 1);
        assert!(paid.object_view(target).tapped);
    }
    act(&mut g, Action::DeclineResolutionMana);
    resolve(&mut g);
    assert!(!g.object_view(target).tapped);
}

#[test]
fn cutpurse_lets_the_opponent_keep_a_permanent_for_one_mana() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let source = play(&mut g, "Rishadan Cutpurse");
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let mut paid = g.clone();
    act(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    resolve(&mut paid);
    assert!(paid.on_battlefield(land));
    act(&mut g, Action::DeclineResolutionMana);
    let object = g.object_ref(source);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(land);
    act(&mut g, Action::Sacrifice { object });
    resolve(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn springcaller_mana_survives_main_phase_and_combat() {
    let mut g = scenario(P);
    put(&mut g, P, "Sakura-Tribe Springcaller", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    start_step(&mut g, Step::Upkeep);
    resolve(&mut g);
    let green = [0, 0, 0, 0, 1, 0];
    assert_eq!(g.state.players[P.index()].mana, green);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[P.index()].mana, green);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Upkeep
    });
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn scaretiller_moves_a_land_from_either_zone() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let hand = put(&mut g, P, "Forest", Zone::Hand);
        let grave = put(&mut g, P, "Island", Zone::Graveyard);
        let foreign = put(&mut g, Q, "Plains", Zone::Graveyard);
        let id = put(&mut g, P, "Scaretiller", Zone::Battlefield);
        attack(&mut g, id);
        act(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            let object = g.object_ref(hand);
            advance(&mut g, |g| {
                g.legal_actions().contains(&Action::PutHandLand { object })
            });
            let mut skip = g.clone();
            act(&mut skip, Action::DeclineHandEntry);
            resolve(&mut skip);
            assert_eq!(skip.object_view(hand).zone, Zone::Hand);
            act(&mut g, Action::PutHandLand { object });
            resolve(&mut g);
            assert!(g.on_battlefield(hand) && g.object_view(hand).tapped);
            assert_eq!(g.object_view(grave).zone, Zone::Graveyard);
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(foreign),
                },
            );
            triggered(&mut g, &[Target::Card(grave)]);
            assert!(g.on_battlefield(grave) && g.object_view(grave).tapped);
            assert_eq!(g.object_view(hand).zone, Zone::Hand);
        }
    }
}

#[test]
fn soulstinger_reads_minus_counters_on_the_departing_creature() {
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Bag End Porter", Zone::Battlefield);
    let source = play(&mut g, "Soulstinger");
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    triggered(&mut g, &[Target::Card(source)]);
    assert_eq!(stats(&g, source), (2, 3));
    g.move_object(source, Zone::Graveyard);
    triggered(&mut g, &[Target::Card(target)]);
    assert_eq!(g.counter_count(target, CounterKind::MinusOne), 2);
    assert_eq!(g.counter_count(source, CounterKind::MinusOne), 0);
}

#[test]
fn spider_clone_adds_only_to_existing_plus_counters() {
    let mut g = scenario(P);
    let marked = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for id in [marked, theirs] {
        g.add_counter(id, CounterKind::PlusOne, 2);
    }
    g.add_counter(other, CounterKind::Charge, 1);
    let body = play(&mut g, "Twisted Spider-Clone");
    resolve(&mut g);
    for (id, n) in [(marked, 3), (other, 0), (theirs, 2), (body, 0)] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), n);
    }
}

#[test]
fn forger_allocates_counters_as_the_trigger_goes_on_the_stack() {
    let mut g = scenario(P);
    let rival = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let source = play(&mut g, "Wurmskin Forger");
    pass_pair(&mut g);
    choose_targets(&mut g, &[Target::Card(source), Target::Card(rival)]);
    reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
    for amount in [2, 1] {
        act(&mut g, Action::AllocateTargetAmount { amount });
    }
    let mut lost = g.clone();
    lost.move_object(rival, Zone::Hand);
    resolve(&mut lost);
    assert_eq!(stats(&lost, source), (4, 4));
    resolve(&mut g);
    assert_eq!(stats(&g, rival), (3, 3));
    assert_eq!(stats(&g, source), (4, 4));
}
