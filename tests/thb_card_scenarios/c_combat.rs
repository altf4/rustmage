//! Combat checks for block requirements and damage from several creatures.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const D: Player = Player::P1;

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.begin_step(Step::BeginCombat);
    act(g, Action::Pass);
    act(g, Action::Pass);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
}

fn damage(g: &mut Game) {
    for _ in 0..16 {
        if g.state.step == Step::CombatDamage && g.state.pending == Pending::Priority {
            settle(g);
            return;
        }
        if let Some(range) = g.damage_assignment_range() {
            branch(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            act(g, Action::Pass);
        }
    }
    panic!("combat never reached damage");
}

#[test]
fn boar_requires_every_able_creature_and_draws_for_each_blockers_controller() {
    let mut g = scenario(P);
    let boar = put(&mut g, P, "Nessian Boar", Zone::Battlefield);
    assert_eq!(stats(&g, boar), (10, 6));
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let first = put(&mut g, D, "Bear Cub", Zone::Battlefield);
    let last = put(&mut g, D, "Grizzly Bears", Zone::Battlefield);
    let tapped = put(&mut g, D, "Hill Giant", Zone::Battlefield);
    g.state.objects[tapped as usize].tapped = true;
    attack(&mut g, &[boar, other]);
    reject(
        &mut g,
        Action::Block {
            blocker: first,
            attacker: other,
        },
    );
    for blocker in [first, last] {
        reject(&mut g, Action::FinishBlockers);
        branch(
            &mut g,
            Action::Block {
                blocker,
                attacker: boar,
            },
        );
    }
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    for _ in 0..2 {
        if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    let mut changed = g.clone();
    changed.change_controller(changed.object_ref(last), P);
    changed.move_object(last, Zone::Exile);
    settle(&mut changed);
    assert_eq!((changed.hand_count(P), changed.hand_count(D)), (1, 1));
    settle(&mut g);
    assert_eq!((g.hand_count(P), g.hand_count(D)), (0, 2));
}

#[test]
fn viper_kills_a_much_larger_chimera_and_its_controller_draws_three() {
    let mut g = scenario(D);
    let chimera = put(&mut g, D, "Treeshaker Chimera", Zone::Battlefield);
    let viper = put(&mut g, P, "Moss Viper", Zone::Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, chimera), (8, 5));
    assert_eq!(stats(&g, viper), (1, 1));
    assert!(g.keywords(viper).contains(Keywords::DEATHTOUCH));
    attack(&mut g, &[chimera]);
    act(
        &mut g,
        Action::Block {
            blocker: cub,
            attacker: chimera,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    branch(
        &mut g,
        Action::Block {
            blocker: viper,
            attacker: chimera,
        },
    );
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.hand_count(D), 0);
    damage(&mut g);
    assert_eq!(g.object_view(chimera).zone, Zone::Graveyard);
    assert_eq!((g.hand_count(D), g.hand_count(P)), (3, 0));
}

#[test]
fn hydra_prevents_seven_combat_damage_from_two_creatures_and_adds_two_counters() {
    let mut g = scenario(P);
    let hydra = put(&mut g, P, "Ironscale Hydra", Zone::Battlefield);
    let giant = put(&mut g, D, "Nyxborn Colossus", Zone::Battlefield);
    let viper = put(&mut g, D, "Moss Viper", Zone::Battlefield);
    assert_eq!(stats(&g, giant), (6, 7));
    assert_eq!(g.object_view(giant).kinds, 33);
    assert!(g.has_subtype(giant, "Giant"));
    assert!(!g.object_view(giant).card.has_rules_abilities());
    assert_eq!(stats(&g, hydra), (5, 5));
    attack(&mut g, &[hydra]);
    for blocker in [giant, viper] {
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: hydra,
            },
        );
    }
    branch(&mut g, Action::FinishBlockers);
    damage(&mut g);
    assert_eq!(g.object_view(hydra).zone, Zone::Battlefield);
    assert_eq!(g.object_view(hydra).damage, 0);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, hydra), (7, 7));
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[P.index()].mana[3] = 1;
    cast(&mut g, shock, Some(Target::Card(hydra)));
    settle(&mut g);
    assert_eq!(g.object_view(hydra).damage, 2);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 2);
}
