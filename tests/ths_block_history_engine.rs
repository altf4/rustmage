//! Declared blocking relationships have distinct combat and turn durations.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const EXTRA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

const BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(0, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(None)],
    }],
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(g) {
            return;
        }
        match g.state.pending {
            Pending::Priority => act(g, Action::Pass),
            Pending::Damage => {
                let range = g.damage_assignment_range().unwrap();
                act(
                    g,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            ref pending => panic!("unexpected combat decision {pending:?}"),
        }
    }
    panic!("combat checkpoint not reached");
}

fn extra(g: &mut Game) {
    let spell = put(g, P, "Divination", Zone::Hand);
    cast(g, spell, None);
    settle(g);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    reach(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    reach(g, |g| g.state.pending == Pending::Blockers);
}
fn block(g: &mut Game, pairs: &[(CardId, CardId)]) {
    for &(blocker, attacker) in pairs {
        act(g, Action::Block { blocker, attacker });
    }
    branch(g, Action::FinishBlockers);
}

#[test]
fn earlier_blockers_and_current_blockers_do_not_share_a_visit_index() {
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCKER), (Card::Divination, &EXTRA)]);
    let mut g = scenario(P);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let [x, y] = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
    extra(&mut g);
    attack(&mut g, &[a]);
    block(&mut g, &[(x, a)]);
    attack(&mut g, &[b]);
    block(&mut g, &[(y, b)]);
    let [x, y] = [x, y].map(|id| g.object_ref(id));
    assert!(g.permanent_blocked_this_turn(x));
    assert!(!g.declared_block_this_combat(x));
    assert!(g.declared_block_this_combat(y));
    for current_first in [false, true] {
        ability_evaluation::during_visit(&g, || {
            if current_first {
                assert!(!g.declared_block_this_combat(x));
            }
            assert!(g.permanent_blocked_this_turn(x));
            assert!(!g.declared_block_this_combat(x));
            assert!(g.permanent_blocked_this_turn(y));
            assert!(g.declared_block_this_combat(y));
        });
    }
}
