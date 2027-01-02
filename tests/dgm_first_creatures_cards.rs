use crate::{
    activation,
    flows::{advance, attack},
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn ascended_lawmage_takes_friendly_growth_but_evades_shock_and_ground_blockers() {
    let mut g = scenario(P);
    let lawmage = put(&mut g, P, "Ascended Lawmage", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    cast(&mut g, growth, Some(Target::Card(lawmage)));
    settle(&mut g);
    assert_eq!(stats(&g, lawmage), (6, 5));
    let mut response = g.clone();
    act(&mut response, Action::Pass);
    let shock = put(&mut response, Q, "Shock", Hand);
    act(&mut response, Action::AnnounceCast { card: shock });
    reject(&mut response, target_card(lawmage));
    aim(&mut response, Target::Card(blocker));
    attack(&mut g, lawmage);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            blocker,
            attacker: lawmage,
        },
    );
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

#[test]
fn blood_baron_lifelink_turns_on_both_bonuses_at_the_exact_thresholds() {
    let mut g = scenario(P);
    let baron = put(&mut g, P, "Blood Baron of Vizkopa", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    for spell in ["Murder", "Pacifism"] {
        let mut response = g.clone();
        let card = put(&mut response, P, spell, Hand);
        act(&mut response, Action::AnnounceCast { card });
        reject(&mut response, target_card(baron));
        aim(&mut response, Target::Card(bear));
    }
    g.state.players[P.index()].life = 26;
    g.state.players[Q.index()].life = 14;
    assert_eq!(stats(&g, baron), (4, 4));
    assert!(!g.keywords(baron).contains(Keywords::FLYING));
    attack(&mut g, baron);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[P.index()].life, 30);
    assert_eq!(g.state.players[Q.index()].life, 10);
    assert_eq!(stats(&g, baron), (10, 10));
    assert!(g.keywords(baron).contains(Keywords::FLYING));
    for (ours, theirs) in [(29, 10), (30, 11)] {
        let mut below = g.clone();
        below.state.players[P.index()].life = ours;
        below.state.players[Q.index()].life = theirs;
        assert_eq!(stats(&below, baron), (4, 4));
        assert!(!below.keywords(baron).contains(Keywords::FLYING));
    }
    g.change_controller(g.object_ref(baron), Q);
    assert_eq!(stats(&g, baron), (4, 4));
    assert!(!g.keywords(baron).contains(Keywords::FLYING));
}

#[test]
fn exava_can_decline_unleash_to_block_or_take_the_counter_and_attack() {
    let mut g = scenario(P);
    let exava = put(&mut g, P, "Exava, Rakdos Blood Witch", Hand);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    cast(&mut g, exava, None);
    passes(&mut g);
    for counter in [false, true] {
        let mut entered = g.clone();
        branch(&mut entered, Action::ChooseEntryUnleash { counter });
        assert_eq!(
            stats(&entered, exava),
            if counter { (4, 4) } else { (3, 3) }
        );
        assert!(
            entered
                .keywords(exava)
                .contains(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
        );
        let mut offense = entered.clone();
        attack(&mut offense, exava);
        advance(&mut entered, |g| g.state.pending == Pending::Attackers);
        act(&mut entered, Action::FinishAttackers);
        advance(&mut entered, |g| {
            g.state.active == Q && g.state.step == Step::Main1
        });
        attack(&mut entered, bear);
        advance(&mut entered, |g| g.state.pending == Pending::Blockers);
        let block = Action::Block {
            blocker: exava,
            attacker: bear,
        };
        if counter {
            reject(&mut entered, block);
        } else {
            act(&mut entered, block);
            act(&mut entered, Action::FinishBlockers);
            advance(&mut entered, |g| g.state.step == Step::FirstStrikeDamage);
            assert_eq!(entered.object_view(bear).zone, Graveyard);
            assert_eq!(entered.object_view(exava).damage, 0);
        }
    }
}

#[test]
fn korozda_gorgon_spends_the_last_haste_counter_before_the_target_can_respond() {
    let mut g = scenario(P);
    put(&mut g, P, "Exava, Rakdos Blood Witch", Battlefield);
    let gorgon = put(&mut g, P, "Korozda Gorgon", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Hand);
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    cast(&mut g, ally, None);
    settle(&mut g);
    assert_eq!(stats(&g, gorgon), (2, 5));
    assert!(g.keywords(gorgon).contains(Keywords::DEATHTOUCH));
    g.add_counter(enemy, CounterKind::PlusOne, 1);
    g.add_counter(ally, CounterKind::Charge, 1);
    assert!(!g.keywords(ally).contains(Keywords::HASTE));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    reject(&mut g, activation(gorgon, 0));
    for (payer, target) in [(ally, enemy), (gorgon, gorgon)] {
        let mut paid = g.clone();
        paid.add_counter(payer, CounterKind::PlusOne, 1);
        assert!(paid.keywords(payer).contains(Keywords::HASTE));
        paid.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut paid, activation(gorgon, 0));
        let target_first = paid.legal_actions().contains(&target_card(target));
        if target_first {
            aim(&mut paid, Target::Card(target));
        }
        for (id, counter) in [(enemy, CounterKind::PlusOne), (ally, CounterKind::Charge)] {
            let object = paid.object_ref(id);
            reject(
                &mut paid,
                Action::ChooseCreatureCounterCost { object, counter },
            );
        }
        let object = paid.object_ref(payer);
        branch(
            &mut paid,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::PlusOne,
            },
        );
        if !target_first {
            aim(&mut paid, Target::Card(target));
        }
        pay_if_pending(&mut paid);
        assert_eq!(paid.state.players[P.index()].mana, [0; 6]);
        assert!(!paid.keywords(payer).contains(Keywords::HASTE));
        assert_eq!(paid.counter_count(payer, CounterKind::PlusOne), 0);
        assert_eq!(paid.counter_count(ally, CounterKind::Charge), 1);
        assert!(!paid.object_view(gorgon).tapped);
        let mut stale = paid.clone();
        stale.move_object(target, Hand);
        settle(&mut stale);
        assert_eq!(stale.counter_count(payer, CounterKind::PlusOne), 0);
        let (p, t) = stats(&paid, target);
        settle(&mut paid);
        assert_eq!(stats(&paid, target), (p - 1, t - 1));
        paid.finish_cleanup();
        assert_eq!(stats(&paid, target), (p, t));
    }
}

#[test]
fn feral_animist_uses_nonnegative_power_each_time_the_ability_resolves() {
    let mut g = scenario(P);
    let animist = put(&mut g, P, "Feral Animist", Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 6];
    for _ in 0..2 {
        act(&mut g, activation(animist, 0));
        pay(&mut g);
    }
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, animist), (2, 1));
    let mut negative = g.clone();
    act(&mut negative, Action::Pass);
    let surge = put(&mut negative, Q, "Hydrosurge", Hand);
    cast(&mut negative, surge, Some(Target::Card(animist)));
    settle(&mut negative);
    assert_eq!(stats(&negative, animist), (-3, 1));
    passes(&mut g);
    assert_eq!(stats(&g, animist), (4, 1));
    passes(&mut g);
    assert_eq!(stats(&g, animist), (8, 1));
    g.finish_cleanup();
    assert_eq!(stats(&g, animist), (2, 1));
}

#[test]
fn fluxcharger_switches_after_other_modifiers_and_can_switch_back_or_decline() {
    let mut g = scenario(P);
    let weird = put(&mut g, P, "Fluxcharger", Battlefield);
    assert!(g.keywords(weird).contains(Keywords::FLYING));
    let pump = put(&mut g, P, "Rush of Adrenaline", Hand);
    cast(&mut g, pump, Some(Target::Card(weird)));
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&g, weird), (5, 1));
    settle(&mut g);
    assert_eq!(stats(&g, weird), (6, 3));
    let draw = put(&mut g, P, "Divination", Hand);
    cast(&mut g, draw, None);
    passes(&mut g);
    for accept in [false, true] {
        let mut twice = g.clone();
        branch(&mut twice, Action::ChooseOptional { accept });
        settle(&mut twice);
        assert_eq!(stats(&twice, weird), if accept { (3, 6) } else { (6, 3) });
        twice.finish_cleanup();
        assert_eq!(stats(&twice, weird), (1, 5));
    }
}

#[test]
fn opposing_shock_leaves_damage_that_can_kill_fluxcharger_before_its_spell_resolves() {
    let mut g = scenario(P);
    let weird = put(&mut g, P, "Fluxcharger", Battlefield);
    act(&mut g, Action::Pass);
    let shock = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(weird)));
    settle(&mut g);
    assert_eq!(g.object_view(weird).damage, 2);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    cast(&mut g, growth, Some(Target::Card(weird)));
    passes(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(weird).zone, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(growth).zone, Graveyard);
}
