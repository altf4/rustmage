//! Additional combat interactions for reprints already represented in other suites.
use crate::{flows::advance, forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn pegasus_grants_flying_to_attacking_humans_only_until_cleanup() {
    let mut g = scenario(P);
    let pegasus = put(&mut g, P, "Cavalry Pegasus", Battlefield);
    let human = put(&mut g, P, "Akroan Crusader", Battlefield);
    let idle = put(&mut g, P, "Akroan Crusader", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Battlefield);
    assert!(g.keywords(pegasus).contains(Keywords::FLYING));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [pegasus, human, bear] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    assert!(!g.keywords(human).contains(Keywords::FLYING));
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    assert!(g.keywords(human).contains(Keywords::FLYING));
    for card in [idle, bear] {
        assert!(!g.keywords(card).contains(Keywords::FLYING));
    }
    let block = |attacker| Action::Block { blocker, attacker };
    reject(&mut g, block(human));
    branch(&mut g, block(bear));
    act(&mut g, Action::FinishBlockers);
    g.finish_cleanup();
    assert!(!g.keywords(human).contains(Keywords::FLYING));
    assert!(g.keywords(pegasus).contains(Keywords::FLYING));
}

#[test]
fn harpy_can_block_a_flyer_and_verdict_rechecks_combat_status() {
    let mut g = scenario(Q);
    let harpy = put(&mut g, Q, "Blood-Toll Harpy", Hand);
    cast(&mut g, harpy, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[1].life, 19);
    assert!(g.keywords(harpy).contains(Keywords::FLYING));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    let attacker = put(&mut g, P, "Serra Angel", Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    assert_eq!(g.state.active, P);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(
        &mut g,
        Action::Block {
            blocker: harpy,
            attacker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    let verdict = put(&mut g, P, "Divine Verdict", Hand);
    cast(&mut g, verdict, Some(Target::Card(harpy)));
    let mut removed = g.clone();
    removed.remove_from_combat(harpy, removed.object_ref(harpy));
    settle(&mut removed);
    assert!(removed.on_battlefield(harpy));
    settle(&mut g);
    assert_eq!(g.object_view(harpy).zone, Graveyard);
    assert!(g.on_battlefield(attacker));
}

#[test]
fn heroic_creates_one_red_soldier_ready_to_attack_beside_the_hasty_minotaur() {
    let mut g = scenario(P);
    let crusader = put(&mut g, P, "Akroan Crusader", Hand);
    cast(&mut g, crusader, None);
    settle(&mut g);
    let pump = put(&mut g, P, "Giant Growth", Hand);
    cast(&mut g, pump, Some(Target::Card(crusader)));
    settle(&mut g);
    let soldiers: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(soldiers.len(), 1);
    let soldier = soldiers[0];
    assert_eq!(stats(&g, soldier), (1, 1));
    assert!(g.has_subtype(soldier, "Soldier"));
    assert_eq!(g.object_view(soldier).colors, colors::RED);
    let minotaur = put(&mut g, P, "Minotaur Skullcleaver", Hand);
    cast(&mut g, minotaur, None);
    settle(&mut g);
    assert_eq!(stats(&g, minotaur), (4, 2));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: crusader });
    for card in [soldier, minotaur] {
        assert!(g.keywords(card).contains(Keywords::HASTE));
        branch(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    g.finish_cleanup();
    assert_eq!(stats(&g, minotaur), (2, 2));
    assert!(g.keywords(minotaur).contains(Keywords::HASTE));
}
