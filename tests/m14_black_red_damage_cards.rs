//! Divided damage and the source, recipient and amount of a live event.
use crate::{
    activation,
    flows::{advance, attack, choose_targets},
    forks::{aim, branch},
    passes, pay_if_pending, pay_with,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

pub(super) fn flames(g: &mut Game, owner: Player, shares: &[(Target, u64)]) -> CardId {
    let card = put(g, owner, "Flames of the Firebrand", Hand);
    act(g, Action::AnnounceCast { card });
    reject(g, Action::FinishTargets);
    for &(target, _) in shares {
        branch(g, Action::ChooseTarget { target });
        reject(g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        branch(g, Action::FinishTargets);
    }
    for &(target, amount) in shares {
        if let Some(view) = g.target_amount_choice() {
            assert_eq!(view.target.target, target);
            reject(g, Action::AllocateTargetAmount { amount: 0 });
            reject(
                g,
                Action::AllocateTargetAmount {
                    amount: view.maximum + 1,
                },
            );
            branch(g, Action::AllocateTargetAmount { amount });
        }
    }
    pay(g);
    let assignments = g.state.stack[0].target_allocations.as_ref().unwrap();
    assert_eq!(assignments.len(), shares.len());
    for (row, &(target, amount)) in assignments.iter().zip(shares) {
        assert_eq!((row.target.target, row.amount), (target, amount));
    }
    card
}

#[test]
fn flames_commit_positive_shares_before_payment_and_never_redistribute_a_lost_share() {
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Rotting Mastodon", Battlefield);
    let second = put(&mut g, Q, "Rotting Mastodon", Battlefield);
    let mut single = g.clone();
    flames(&mut single, P, &[(Target::Card(first), 3)]);
    settle(&mut single);
    assert_eq!(single.object_view(first).damage, 3);

    let mut split = g.clone();
    flames(
        &mut split,
        P,
        &[(Target::Card(first), 2), (Target::Card(second), 1)],
    );
    split.move_object(first, Exile);
    split.move_object(first, Battlefield);
    settle(&mut split);
    assert_eq!(split.object_view(first).damage, 0);
    assert_eq!(split.object_view(second).damage, 1);

    put(&mut g, P, "Pyromancer's Gauntlet", Battlefield);
    let phoenix = put(&mut g, P, "Chandra's Phoenix", Graveyard);
    flames(
        &mut g,
        P,
        &[
            (Target::Card(first), 1),
            (Target::Card(second), 1),
            (Target::Player(Q), 1),
        ],
    );
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.object_view(first).damage, 3);
    assert_eq!(g.object_view(second).damage, 3);
    settle(&mut g);
    assert_eq!(g.object_view(phoenix).zone, Hand);
}

#[test]
fn sanguine_bond_uses_one_actual_gain_per_source_and_causes_life_loss_on_either_turn() {
    let mut g = scenario(P);
    let bond = put(&mut g, P, "Sanguine Bond", Hand);
    cast(&mut g, bond, None);
    settle(&mut g);
    let mut hit = g.clone();
    put(&mut hit, P, "Soulfire Grand Master", Battlefield);
    let body = put(&mut hit, Q, "Hill Giant", Battlefield);
    flames(
        &mut hit,
        P,
        &[(Target::Card(body), 2), (Target::Player(Q), 1)],
    );
    passes(&mut hit);
    assert_eq!(hit.state.players[0].life, 23);
    assert_eq!(hit.state.players[1].life, 19);
    assert_eq!(hit.state.players[0].life_gain_events_this_turn, 1);
    reject(
        &mut hit,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut hit, Target::Player(Q));
    assert_eq!(hit.state.stack.len(), 1);
    act(&mut hit, Action::Pass);
    let passage = put(&mut hit, Q, "Safe Passage", Hand);
    cast(&mut hit, passage, None);
    hit.move_object(bond, Exile);
    settle(&mut hit);
    assert_eq!(hit.state.players[1].life, 16);

    let mut combat = g.clone();
    let children = [(); 2].map(|_| put(&mut combat, P, "Child of Night", Battlefield));
    advance(&mut combat, |g| g.state.pending == Pending::Attackers);
    for card in children {
        act(&mut combat, Action::Attack { card });
    }
    act(&mut combat, Action::FinishAttackers);
    passes(&mut combat);
    act(&mut combat, Action::FinishBlockers);
    passes(&mut combat);
    assert_eq!(combat.state.players[0].life, 24);
    assert_eq!(combat.state.players[0].life_gain_events_this_turn, 2);
    for _ in 0..6 {
        if combat.state.pending == Pending::Priority {
            break;
        }
        choose(&mut combat, |a| {
            matches!(
                a,
                Action::PutTrigger { .. }
                    | Action::ChooseTarget {
                        target: Target::Player(Q)
                    }
                    | Action::FinishTargets
            )
        });
    }
    assert_eq!(combat.state.stack.len(), 2);
    passes(&mut combat);
    assert_eq!(combat.state.players[1].life, 14);
    settle(&mut combat);
    assert_eq!(combat.state.players[1].life, 12);

    let mut other = scenario(Q);
    put(&mut other, P, "Sanguine Bond", Battlefield);
    let healing = put(&mut other, Q, "Revitalize", Hand);
    cast(&mut other, healing, None);
    settle(&mut other);
    assert_eq!(other.state.players[1].life, 23);
    act(&mut other, Action::Pass);
    let healing = put(&mut other, P, "Revitalize", Hand);
    cast(&mut other, healing, None);
    passes(&mut other);
    aim(&mut other, Target::Player(Q));
    settle(&mut other);
    assert_eq!(
        (other.state.players[0].life, other.state.players[1].life),
        (23, 20)
    );
}

#[test]
fn phoenix_returns_only_for_actual_opposing_damage_from_a_friendly_red_spell_or_walker() {
    let mut g = scenario(P);
    let phoenix = put(&mut g, P, "Chandra's Phoenix", Graveyard);
    let rival = put(&mut g, Q, "Chandra's Phoenix", Graveyard);
    let exact = g.object_ref(phoenix);
    let shock = put(&mut g, P, "Shock", Hand);
    let mut stopped = g.clone();
    cast(&mut stopped, shock, Some(Target::Player(Q)));
    act(&mut stopped, Action::Pass);
    let passage = put(&mut stopped, Q, "Safe Passage", Hand);
    cast(&mut stopped, passage, None);
    settle(&mut stopped);
    assert_eq!(stopped.state.players[1].life, 20);
    assert_eq!(stopped.object_ref(phoenix), exact);

    let mut black = g.clone();
    put(&mut black, P, "Swamp", Battlefield);
    let corrupt = put(&mut black, P, "Corrupt", Hand);
    cast(&mut black, corrupt, Some(Target::Player(Q)));
    settle(&mut black);
    assert_eq!(black.state.players[1].life, 19);
    assert_eq!(black.object_ref(phoenix), exact);

    put(&mut g, P, "Pyromancer's Gauntlet", Battlefield);
    let mut enchantment = g.clone();
    let barrage = put(&mut enchantment, P, "Barrage of Expendables", Battlefield);
    let cost = put(&mut enchantment, P, "Bear Cub", Battlefield);
    act(&mut enchantment, activation(barrage, 0));
    aim(&mut enchantment, Target::Player(Q));
    pay_with(&mut enchantment, cost);
    settle(&mut enchantment);
    assert_eq!(enchantment.state.players[1].life, 19);
    assert_eq!(enchantment.object_ref(phoenix), exact);

    let mut walker = g.clone();
    let chandra = put(&mut walker, P, "Chandra, Pyromaster", Hand);
    cast(&mut walker, chandra, None);
    settle(&mut walker);
    act(&mut walker, activation(chandra, 0));
    choose_targets(&mut walker, &[Target::Player(Q)]);
    pay_if_pending(&mut walker);
    walker.move_object(chandra, Exile);
    passes(&mut walker);
    assert_eq!(walker.state.players[1].life, 17);
    let mut stale = walker.clone();
    stale.move_object(phoenix, Exile);
    stale.move_object(phoenix, Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(phoenix).zone, Graveyard);
    settle(&mut walker);
    assert_eq!(walker.object_view(phoenix).zone, Hand);
    assert_eq!(walker.object_view(rival).zone, Graveyard);

    let mut self_hit = g.clone();
    cast(&mut self_hit, shock, Some(Target::Player(P)));
    settle(&mut self_hit);
    assert_eq!(self_hit.state.players[0].life, 16);
    for id in [phoenix, rival] {
        assert_eq!(self_hit.object_view(id).zone, Graveyard);
    }

    let victim = put(&mut g, Q, "Rotting Mastodon", Battlefield);
    let outrage = put(&mut g, P, "Chandra's Outrage", Hand);
    cast(&mut g, outrage, Some(Target::Card(victim)));
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(g.object_view(victim).damage, 6);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().object, exact);
    settle(&mut g);
    assert_eq!(g.object_view(phoenix).zone, Hand);
    cast(&mut g, phoenix, None);
    settle(&mut g);
    assert_eq!(stats(&g, phoenix), (2, 2));
    assert!(
        g.keywords(phoenix)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    attack(&mut g, phoenix);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 14);
}
