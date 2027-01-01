//! Printed mana symbols, devotion thresholds, and the four abilities of the Bow.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    ths_green_gold_cards::*,
};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}

#[test]
fn acolyte_counts_its_own_symbol_and_hybrid_mana_then_funds_a_spell() {
    let mut g = scenario(P);
    let druid = put(&mut g, P, "Karametra's Acolyte", Battlefield);
    let hybrid = put(&mut g, P, "Dryad Militant", Battlefield);
    put(&mut g, Q, "Arbor Colossus", Battlefield);
    put(&mut g, P, "Bear Cub", Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    let output = tap(druid, [0, 0, 0, 0, 3, 0]);
    g.state.objects[druid as usize].summoning_sick = true;
    reject(&mut g, output.clone());
    g.state.objects[druid as usize].summoning_sick = false;
    reject(&mut g, tap(druid, [0, 0, 0, 0, 2, 0]));
    let mut less = g.clone();
    less.move_object(hybrid, Hand);
    reject(&mut less, output.clone());
    branch(&mut less, tap(druid, [0, 0, 0, 0, 2, 0]));
    assert_eq!(less.state.players[P.index()].mana, [0, 0, 0, 0, 2, 0]);
    let spell = put(&mut g, P, "Nessian Courser", Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    branch(&mut g, output);
    assert!(g.object_view(druid).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 3, 0]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Battlefield);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn shrine_chooses_one_devotion_total_without_spending_its_own_tap() {
    let mut g = scenario(Q);
    let shrine = put(&mut g, Q, "Nykthos, Shrine to Nyx", Battlefield);
    put(&mut g, Q, "Dryad Militant", Battlefield);
    put(&mut g, Q, "Arbor Colossus", Battlefield);
    put(&mut g, P, "Arbor Colossus", Battlefield);
    let colorless = [0, 0, 0, 0, 0, 1];
    let choose = |production| Action::AnnounceMana {
        card: shrine,
        ability: 1,
        counter_payment: Counters::default(),
        production,
    };
    g.state.players[Q.index()].mana = colorless;
    reject(&mut g, choose([0, 0, 0, 0, 4, 0]));
    let mut plain = g.clone();
    branch(&mut plain, tap(shrine, colorless));
    assert_eq!(plain.state.players[Q.index()].mana, [0, 0, 0, 0, 0, 2]);
    assert!(plain.object_view(shrine).tapped);
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, choose([1, 0, 0, 0, 3, 0]));
    reject(&mut g, choose([0, 0, 0, 0, 3, 0]));
    for amount in [[1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 4, 0], [0; 6]] {
        let mut trial = g.clone();
        branch(&mut trial, choose(amount));
        pay(&mut trial);
        assert_eq!(trial.state.players[Q.index()].mana, amount);
        assert!(trial.object_view(shrine).tapped && trial.state.stack.is_empty());
        reject(&mut trial, tap(shrine, colorless));
    }
}

#[test]
fn the_hunter_counts_current_devotion_and_cannot_grow_a_new_incarnation() {
    let mut g = scenario(P);
    let green = put(&mut g, P, "Arbor Colossus", Battlefield);
    put(&mut g, Q, "Bear Cub", Battlefield);
    let hunter = put(&mut g, P, "Reverent Hunter", Hand);
    cast(&mut g, hunter, None);
    passes(&mut g);
    assert_eq!(stats(&g, hunter), (1, 1));
    let mut blink = g.clone();
    let original = blink.object_ref(hunter);
    blink.move_object(hunter, Hand);
    blink.move_object(hunter, Battlefield);
    assert_ne!(blink.object_ref(hunter), original);
    blink.prepare_triggers();
    assert_eq!(blink.state.stack.len(), 2);
    // The re-entering Hunter has a new trigger above the one for the original object.
    passes(&mut blink);
    assert_eq!(blink.counter_count(hunter, CounterKind::PlusOne), 4);
    assert_eq!(blink.state.stack.len(), 1);
    settle(&mut blink);
    assert_eq!(blink.counter_count(hunter, CounterKind::PlusOne), 4);
    let mut less = g.clone();
    less.move_object(green, Hand);
    settle(&mut less);
    assert_eq!(stats(&less, hunter), (2, 2));
    settle(&mut g);
    assert_eq!(g.counter_count(hunter, CounterKind::PlusOne), 4);
    g.move_object(green, Hand);
    assert_eq!(stats(&g, hunter), (5, 5));
}

#[test]
fn nylea_grants_trample_below_five_and_stops_attacking_when_devotion_falls() {
    let mut g = scenario(P);
    let god = put(&mut g, P, "Nylea, God of the Hunt", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    assert!(!g.is_creature(god));
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    assert!(g.keywords(ally).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
    let mut pump = g.clone();
    pump.state.players[P.index()].mana = [0, 0, 0, 0, 1, 3];
    activate(&mut pump, god, 0, &[enemy]);
    settle(&mut pump);
    assert_eq!(pump.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&pump, enemy), (4, 4));
    end(&mut pump);
    assert_eq!(stats(&pump, enemy), (2, 2));
    let devotion = put(&mut g, P, "Arbor Colossus", Battlefield);
    assert!(g.is_creature(god));
    assert_eq!(stats(&g, god), (6, 6));
    assert!(!g.keywords(god).contains(Keywords::TRAMPLE));
    attackers(&mut g, &[god, ally]);
    g.move_object(devotion, Graveyard);
    assert!(!g.is_creature(god));
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert!(g.keywords(ally).contains(Keywords::TRAMPLE));
}

#[test]
fn caryatid_can_tap_for_each_color_but_cannot_attack_or_be_targeted_by_its_opponent() {
    let mut g = scenario(P);
    let plant = put(&mut g, P, "Sylvan Caryatid", Battlefield);
    assert_eq!(stats(&g, plant), (0, 3));
    assert!(
        g.keywords(plant)
            .contains(Keywords::DEFENDER.union(Keywords::HEXPROOF))
    );
    g.state.players[P.index()].mana = [0; 6];
    for i in 0..5 {
        let mut trial = g.clone();
        let mut output = [0; 6];
        output[i] = 1;
        branch(&mut trial, tap(plant, output));
        assert_eq!(trial.state.players[P.index()].mana, output);
        assert!(trial.object_view(plant).tapped);
    }
    reject(&mut g, tap(plant, [0, 0, 0, 0, 0, 1]));
    let mut attack = g.clone();
    advance(&mut attack, |g| g.state.pending == Pending::Attackers);
    reject(&mut attack, Action::Attack { card: plant });
    let growth = put(&mut g, P, "Giant Growth", Hand);
    g.state.objects[plant as usize].summoning_sick = true;
    reject(&mut g, tap(plant, [0, 0, 0, 0, 1, 0]));
    g.state.objects[plant as usize].summoning_sick = false;
    act(&mut g, Action::AnnounceCast { card: growth });
    aim(&mut g, Target::Card(plant));
    act(&mut g, tap(plant, [0, 0, 0, 0, 1, 0]));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, plant), (3, 6));
    let shock = put(&mut g, Q, "Shock", Hand);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: shock });
    reject(&mut g, target(plant));
}

#[test]
fn removing_the_bow_revises_lethal_damage_even_when_nylea_stops_being_a_creature() {
    let mut root = scenario(P);
    let god = put(&mut root, P, "Nylea, God of the Hunt", Battlefield);
    let bow = put(&mut root, P, "Bow of Nylea", Battlefield);
    let attacker = put(&mut root, P, "Arbor Colossus", Battlefield);
    let blocker = put(&mut root, Q, "Hill Giant", Battlefield);
    assert!(root.is_creature(god));
    attackers(&mut root, &[attacker]);
    passes(&mut root);
    act(&mut root, block(blocker, attacker));
    act(&mut root, Action::FinishBlockers);
    for (keep, lethal) in [(true, 1), (false, 3)] {
        let mut g = root.clone();
        if !keep {
            g.move_object(bow, Graveyard);
        }
        assert_eq!(g.is_creature(god), keep);
        assert!(g.keywords(attacker).contains(Keywords::TRAMPLE));
        assert_eq!(g.keywords(attacker).contains(Keywords::DEATHTOUCH), keep);
        passes(&mut g);
        let target = Target::Card(blocker);
        assert_eq!(g.damage_assignment_range().unwrap().minimum, lethal);
        reject(
            &mut g,
            Action::AssignDamage {
                target,
                amount: lethal - 1,
            },
        );
        branch(
            &mut g,
            Action::AssignDamage {
                target,
                amount: lethal,
            },
        );
        assert_eq!(g.object_view(blocker).zone, Graveyard);
        assert_eq!(g.object_view(attacker).damage, 3);
        assert_eq!(g.state.players[Q.index()].life, if keep { 15 } else { 17 });
    }
}

#[test]
fn bow_checks_attack_status_and_each_mode_target_while_sharing_one_tap() {
    let mut base = scenario(P);
    let bow = put(&mut base, P, "Bow of Nylea", Battlefield);
    let bear = put(&mut base, P, "Bear Cub", Battlefield);
    let other = put(&mut base, P, "Grizzly Bears", Battlefield);
    let flyer = put(&mut base, Q, "Serra Angel", Battlefield);
    assert!(!base.keywords(bear).contains(Keywords::DEATHTOUCH));
    let mut combat = base.clone();
    attackers(&mut combat, &[bear]);
    assert!(combat.keywords(bear).contains(Keywords::DEATHTOUCH));
    for id in [other, flyer] {
        assert!(!combat.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    advance(&mut combat, |g| g.state.step == Step::Main2);
    assert!(!combat.keywords(bear).contains(Keywords::DEATHTOUCH));
    for mode in 0..4 {
        let mut g = base.clone();
        g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
        let library = g.state.players[P.index()].library.clone();
        let [a, b] = ["Mountain", "Shock"].map(|name| put(&mut g, P, name, Graveyard));
        let foreign = put(&mut g, Q, "Island", Graveyard);
        act(&mut g, ability(bow, 0));
        branch(&mut g, Action::ChooseMode { mode });
        match mode {
            0 => aim(&mut g, Target::Card(flyer)),
            1 => {
                reject(&mut g, target(bear));
                aim(&mut g, Target::Card(flyer));
            }
            2 => {}
            _ => {
                reject(&mut g, target(foreign));
                act(&mut g, target(a));
                act(&mut g, target(b));
                act(&mut g, Action::FinishTargets);
            }
        }
        pay(&mut g);
        assert!(g.object_view(bow).tapped);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        if mode == 3 {
            passes(&mut g);
            assert!(g.observe(Q).effect_choice.is_none());
            for id in [b, a] {
                let object = g.object_ref(id);
                branch(&mut g, Action::ChooseEffectObject { object });
            }
        }
        settle(&mut g);
        match mode {
            0 => assert_eq!(g.counter_count(flyer, CounterKind::PlusOne), 1),
            1 => assert_eq!(g.object_view(flyer).damage, 2),
            2 => assert_eq!(g.state.players[P.index()].life, 23),
            _ => {
                let expected: Vec<_> = [a, b].into_iter().chain(library.iter().copied()).collect();
                assert_eq!(
                    g.state.players[P.index()].library.as_slice(),
                    expected.as_slice()
                );
                assert_eq!(g.object_view(foreign).zone, Graveyard);
            }
        }
        g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
        reject(&mut g, ability(bow, 0));
    }
}
