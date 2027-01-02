//! Monstrous status, live land types, and two very different untap restrictions.
use crate::{
    flows::{advance, start_step},
    forks::{aim, branch},
    passes,
    support::*,
    ths_white_blue_devotion_cards::{activate, activation, target},
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Hand};
use rustmage_core::{cards::*, engine::*};

pub(super) fn declare(g: &mut Game, attackers: &[CardId]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn hundred_handed_one_has_one_hundred_block_slots_and_reach_even_after_counter_loss() {
    let mut g = scenario(P);
    let giant = put(&mut g, Q, "Hundred-Handed One", Battlefield);
    let flyer = put(&mut g, P, "Wind Drake", Battlefield);
    let ground = put(&mut g, P, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, giant), (3, 5));
    assert!(g.keywords(giant).contains(Keywords::VIGILANCE));
    assert!(!g.keywords(giant).contains(Keywords::REACH));
    assert_eq!(g.blocker_capacity(giant), 1);
    let block = |attacker| Action::Block {
        blocker: giant,
        attacker,
    };
    let mut ordinary = g.clone();
    declare(&mut ordinary, &[flyer, ground]);
    advance(&mut ordinary, |g| g.state.pending == Pending::Blockers);
    reject(&mut ordinary, block(flyer));
    act(&mut ordinary, block(ground));

    act(&mut g, Action::Pass);
    g.state.players[1].mana = [2, 0, 0, 0, 0, 4];
    reject(&mut g, activation(giant, 0));
    activate(&mut g, giant, [3, 0, 0, 0, 0, 3]);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (6, 8));
    assert_eq!(g.counter_count(giant, CounterKind::PlusOne), 3);
    g.pay_counters(giant, &Counters::of(CounterKind::PlusOne, 3));
    assert_eq!(stats(&g, giant), (3, 5));
    assert!(g.object_view(giant).monstrous);
    assert!(
        g.keywords(giant)
            .contains(Keywords::REACH.union(Keywords::VIGILANCE))
    );
    assert_eq!(g.blocker_capacity(giant), 100);
    act(&mut g, Action::Pass);
    activate(&mut g, giant, [3, 0, 0, 0, 0, 3]);
    settle(&mut g);
    assert_eq!(g.counter_count(giant, CounterKind::PlusOne), 0);
    declare(&mut g, &[flyer, ground]);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(&mut g, block(flyer));
    reject(&mut g, block(flyer));
    branch(&mut g, block(ground));
    assert!(g.state.blocks.is_empty());
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(giant, flyer), (giant, ground)]);
}

#[test]
fn sealock_adds_island_and_intrinsic_mana_to_a_forest_and_unblocks_its_attack() {
    let mut g = scenario(P);
    let monster = put(&mut g, P, "Sealock Monster", Battlefield);
    let land = put(&mut g, Q, "Forest", Battlefield);
    let mine = put(&mut g, P, "Island", Battlefield);
    assert_eq!(stats(&g, monster), (5, 5));
    let mut blocked = g.clone();
    advance(&mut blocked, |g| g.state.pending == Pending::Attackers);
    reject(&mut blocked, Action::Attack { card: monster });
    activate(&mut g, monster, [0, 2, 0, 0, 0, 5]);
    passes(&mut g);
    assert!(g.object_view(monster).monstrous);
    assert_eq!(g.counter_count(monster, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, monster), (8, 8));
    reject(&mut g, target(monster));
    assert!(g.legal_actions().contains(&target(mine)));
    aim(&mut g, Target::Card(land));
    settle(&mut g);
    assert!(g.has_subtype(land, "Island") && g.has_subtype(land, "Forest"));
    let mut declare_attack = g.clone();
    declare(&mut declare_attack, &[monster]);
    assert_eq!(declare_attack.state.attackers[0].card, monster);
    g.move_object(monster, Exile);
    start_step(&mut g, Step::End);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.state.players[1].mana, [0; 6]);
    // The first basic type in color order gets TapMana. The Forest retains
    // green production as a second ability tied to this exact permanent.
    let mut blue = g.clone();
    branch(&mut blue, Action::TapMana { card: land });
    assert_eq!(blue.state.players[1].mana, [0, 1, 0, 0, 0, 0]);
    let grantor = g.object_ref(land);
    let green = Action::TapGrantedMana {
        card: land,
        grantor,
        production: [0, 0, 0, 0, 1, 0],
    };
    branch(&mut g, green.clone());
    assert_eq!(g.state.players[1].mana, [0, 0, 0, 0, 1, 0]);
    g.move_object(land, Exile);
    g.move_object(land, Battlefield);
    assert!(!g.has_subtype(land, "Island"));
    reject(&mut g, green);
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[1].mana, [0, 0, 0, 0, 2, 0]);
}

fn untap_step(g: &mut Game, p: Player) {
    g.state.active = p;
    g.begin_step(Step::Untap);
    assert!(!g.untap_active_player());
}

#[test]
fn kraken_taps_zero_through_four_and_its_untap_lock_requires_continuous_control() {
    let mut g = scenario(P);
    let kraken = put(&mut g, P, "Shipbreaker Kraken", Battlefield);
    let ids = [Q, Q, Q, P, Q].map(|p| put(&mut g, p, "Bear Cub", Battlefield));
    assert_eq!(stats(&g, kraken), (6, 6));
    activate(&mut g, kraken, [0, 2, 0, 0, 0, 6]);
    passes(&mut g);
    assert_eq!(stats(&g, kraken), (10, 10));
    assert_eq!(g.counter_count(kraken, CounterKind::PlusOne), 4);
    assert!(g.object_view(kraken).monstrous);
    for count in 0..=4 {
        let mut trial = g.clone();
        for &id in &ids[..count] {
            act(&mut trial, target(id));
            reject(&mut trial, target(id));
        }
        if count == 4 {
            reject(&mut trial, target(ids[4]));
        }
        if trial.legal_actions().contains(&Action::FinishTargets) {
            branch(&mut trial, Action::FinishTargets);
        }
        if count != 4 {
            settle(&mut trial);
            for (i, id) in ids.into_iter().enumerate() {
                assert_eq!(trial.object_view(id).tapped, i < count);
            }
            continue;
        }
        let [a, b, c, d, extra] = ids;
        trial.tap_objects_as(Q, &[a]);
        let mut expired = trial.clone();
        expired.change_controller(expired.object_ref(kraken), Q);
        expired.change_controller(expired.object_ref(kraken), P);
        settle(&mut expired);
        assert!(expired.object_view(b).tapped);
        untap_step(&mut expired, Q);
        assert!(!expired.object_view(b).tapped);
        let mut gone = trial.clone();
        gone.move_object(kraken, Exile);
        settle(&mut gone);
        assert!(gone.object_view(b).tapped);
        untap_step(&mut gone, Q);
        assert!(!gone.object_view(b).tapped);
        settle(&mut trial);
        assert!(!trial.object_view(extra).tapped);
        assert!(
            [a, b, c, d]
                .into_iter()
                .all(|id| trial.object_view(id).tapped)
        );
        trial.change_controller(trial.object_ref(c), P);
        trial.untap_objects(&[b], untap_rules::UntapCause::Effect);
        assert!(!trial.object_view(b).tapped);
        trial.tap_objects_as(Q, &[b]);
        untap_step(&mut trial, Q);
        untap_step(&mut trial, P);
        assert!(
            [a, b, c, d]
                .into_iter()
                .all(|id| trial.object_view(id).tapped)
        );
        trial.change_controller(trial.object_ref(kraken), Q);
        trial.change_controller(trial.object_ref(kraken), P);
        untap_step(&mut trial, Q);
        untap_step(&mut trial, P);
        assert!(
            [a, b, c, d]
                .into_iter()
                .all(|id| !trial.object_view(id).tapped)
        );
    }
}

fn next_upkeep(g: &mut Game) {
    start_step(g, Step::End);
    passes(g);
    assert_eq!(g.state.step, Step::Upkeep);
}

#[test]
fn triton_tactics_untaps_two_blockers_then_freezes_just_the_attackers_they_blocked_once() {
    let mut g = scenario(P);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, P, "Serra Angel", Battlefield));
    let [x, y, z] = [(); 3].map(|_| put(&mut g, Q, "Wind Drake", Battlefield));
    let tactics = put(&mut g, Q, "Triton Tactics", Hand);
    declare(&mut g, &[a, b, c]);
    g.tap_objects_as(Q, &[x, y]);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: tactics });
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert!(none.object_view(x).tapped && none.object_view(y).tapped);
    advance(&mut none, |s| s.state.step == Step::EndCombat);
    assert_eq!(none.state.stack.len(), 1);
    assert_eq!(none.state.stack[0].controller, Q);
    assert!(none.state.stack[0].event_object.is_none());
    settle(&mut none);
    assert!(none.observe(P).next_controller_untap_locks.is_empty());
    act(&mut g, target(x));
    reject(&mut g, target(x));
    act(&mut g, target(y));
    reject(&mut g, target(z));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    let mut stale = g.clone();
    for id in [x, y] {
        stale.move_object(id, Exile);
        stale.move_object(id, Battlefield);
    }
    settle(&mut stale);
    assert!(stale.observe(P).delayed_steps.is_none());
    assert_eq!(stats(&stale, x), (2, 2));
    assert_eq!(stats(&stale, y), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, z), (2, 2));
    for id in [x, y] {
        assert!(!g.object_view(id).tapped);
        assert_eq!(stats(&g, id), (2, 5));
    }
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for (blocker, attacker) in [(x, a), (y, b), (z, c)] {
        act(&mut g, Action::Block { blocker, attacker });
    }
    branch(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert!(!g.on_battlefield(z));
    assert!([a, b, c].into_iter().all(|id| !g.object_view(id).tapped));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped && !g.object_view(c).tapped);
    assert_eq!(
        g.observe(Q).next_controller_untap_locks,
        [a, b].map(|id| g.object_ref(id))
    );
    next_upkeep(&mut g);
    assert_eq!(stats(&g, x), (2, 2));
    assert_eq!(stats(&g, y), (2, 2));
    next_upkeep(&mut g);
    assert_eq!(g.state.active, P);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped);
    assert!(g.observe(P).next_controller_untap_locks.is_empty());
    next_upkeep(&mut g);
    next_upkeep(&mut g);
    assert!(!g.object_view(a).tapped && !g.object_view(b).tapped);
}
