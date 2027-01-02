use crate::{
    flows::{advance, attack, resolve},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn advent_answers_a_spell_then_tramples_over_a_bear() {
    let mut g = scenario(Q);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    let shock = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    let advent = put(&mut g, P, "Advent of the Wurm", Hand);
    cast(&mut g, advent, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let attacker = tokens[0];
    assert!(g.has_subtype(attacker, "Wurm"));
    assert_eq!(stats(&g, attacker), (5, 5));
    assert_eq!(g.object_view(attacker).colors, colors::GREEN);
    assert!(g.keywords(attacker).contains(Keywords::TRAMPLE));
    settle(&mut g);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == P && g.state.step == Step::Main1
    });
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    branch(
        &mut g,
        Action::AssignDamage {
            target: Target::Card(blocker),
            amount: 2,
        },
    );
    assert_eq!(g.state.players[Q.index()].life, 17);
    assert_eq!(g.object_view(blocker).zone, Graveyard);
}

#[test]
fn blaze_commando_counts_one_damage_event_and_moa_counts_both_soldiers() {
    let mut g = scenario(P);
    let commando = put(&mut g, P, "Blaze Commando", Battlefield);
    put(&mut g, Q, "Blaze Commando", Battlefield);
    let moa = put(&mut g, P, "Bronzebeak Moa", Hand);
    cast(&mut g, moa, None);
    settle(&mut g);
    assert_eq!(stats(&g, moa), (2, 2));
    let sweep = put(&mut g, P, "End the Festivities", Hand);
    cast(&mut g, sweep, None);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 19);
    assert_eq!(stats(&g, commando), (5, 3));
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    let soldiers: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(soldiers.len(), 2);
    assert_eq!(stats(&g, moa), (8, 8));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in soldiers {
        assert!(g.has_subtype(card, "Soldier"));
        assert_eq!(stats(&g, card), (1, 1));
        assert_eq!(g.object_view(card).colors, colors::RED | colors::WHITE);
        assert!(g.keywords(card).contains(Keywords::HASTE));
        act(&mut g, Action::Attack { card });
    }
    reject(&mut g, Action::Attack { card: moa });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(stats(&g, moa), (2, 2));
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn emmara_shields_only_friendly_creature_tokens_through_lethal_damage() {
    let mut g = scenario(P);
    let emmara = put(&mut g, P, "Emmara Tandris", Hand);
    cast(&mut g, emmara, None);
    settle(&mut g);
    assert_eq!(stats(&g, emmara), (5, 7));
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let mut wurms = Vec::new();
    for player in [P, Q] {
        let advent = put(&mut g, player, "Advent of the Wurm", Hand);
        if player != P {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, advent, None);
        settle(&mut g);
        wurms.push(g.controlled_token_ids(player).next().unwrap());
    }
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(wurms[0])));
    settle(&mut g);
    assert_eq!(g.object_view(wurms[0]).damage, 0);
    let land = put(&mut g, Q, "Forest", Battlefield);
    let sweep = put(&mut g, P, "Star of Extinction", Hand);
    cast(&mut g, sweep, Some(Target::Card(land)));
    settle(&mut g);
    for id in [emmara, bear] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    assert_eq!(g.controlled_token_ids(P).collect::<Vec<_>>(), [wurms[0]]);
    assert_eq!(g.object_view(wurms[0]).damage, 0);
}
