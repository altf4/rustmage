//! Temporary combat restrictions from activated abilities.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets, start_step};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn commit(g: &mut Game, id: CardId) {
    choose_targets(g, &[Target::Card(id)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

#[test]
fn trumpeter_prevents_attacking_or_blocking_until_cleanup() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Thundersong Trumpeter", Zone::Battlefield);
        let target = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        apply_raw_and_index(&mut g, activate(source));
        commit(&mut g, target);
        assert!(g.object_view(source).tapped);
        assert!(!g.object_view(target).tapped);
        for expired in [false, true] {
            let mut branch = g.clone();
            if expired {
                branch.begin_step(Step::Cleanup);
                branch.finish_cleanup();
                branch.state.active = P;
                start_step(&mut branch, Step::Main1);
            }
            let declaration = if owner == P {
                advance(&mut branch, |g| g.state.pending == Pending::Attackers);
                Action::Attack { card: target }
            } else {
                attack(&mut branch, attacker);
                advance(&mut branch, |g| g.state.pending == Pending::Blockers);
                Action::Block {
                    attacker,
                    blocker: target,
                }
            };
            if expired {
                apply_raw_and_index(&mut branch, declaration);
            } else {
                reject(&mut branch, declaration);
            }
        }
    }
}

#[test]
fn missionary_requires_a_blocked_attacker_and_spares_its_blockers() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Benalish Missionary", Zone::Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut g, attacker);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, activate(source));
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, activate(source));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    apply_raw_and_index(&mut g, activate(source));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    commit(&mut g, attacker);
    assert!(g.object_view(source).tapped);
    advance(&mut g, |g| {
        g.state.step == Step::EndCombat && g.state.pending == Pending::Priority
    });
    assert_eq!(g.object_view(attacker).damage, 2);
    assert!(g.on_battlefield(blocker));
    assert_eq!(g.object_view(blocker).damage, 0);
}
