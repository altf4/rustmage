use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use crate::flows::{advance, apply_raw_and_index, attack};
#[test]
fn storm_reuses_the_cast_snapshot_and_allows_new_targets() {
    for name in [
        "Weather the Storm",
        "Reaping the Graves",
        "Astral Steel",
        "Ground Rift",
        "Hindering Touch",
        "Scattershot",
        "Sprouting Vines",
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Grizzly Bears", Zone::Hand);
        let source = put(&mut g, P, name, Zone::Hand);
        let zone = if name == "Reaping the Graves" {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        let owner = if name == "Ground Rift" { P.other() } else { P };
        let a = put(&mut g, owner, "Hill Giant", zone);
        let b = put(&mut g, owner, "Grizzly Bears", zone);
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        cast(&mut g, first, None);
        if name != "Hindering Touch" {
            settle(&mut g);
        }
        let target = match name {
            "Weather the Storm" | "Sprouting Vines" => None,
            "Hindering Touch" => Some(Target::Spell(first)),
            _ => Some(Target::Card(a)),
        };
        cast(&mut g, source, target);
        assert!(
            g.state
                .stack
                .iter()
                .chain(&g.state.pending_triggers)
                .chain(&g.state.ordering_triggers)
                .any(|item| item
                    .copy_event
                    .as_deref()
                    .is_some_and(|event| event.amount == 1)),
            "{name}"
        );
        let mut changed = false;
        let mut searched = 0;
        let mut tax = 0;
        for _ in 0..72 {
            g.prepare_triggers();
            if g.state.pending == Pending::Priority
                && g.state.stack.is_empty()
                && g.state.resolving.is_none()
            {
                break;
            }
            let actions = g.legal_actions();
            if !changed
                && actions.contains(&Action::SetStackTarget {
                    index: 0,
                    target: Target::Card(b),
                })
            {
                apply_raw_and_index(
                    &mut g,
                    Action::SetStackTarget {
                        index: 0,
                        target: Target::Card(b),
                    },
                );
                changed = true;
            } else if actions.contains(&Action::DeclineResolutionMana) {
                if tax == 0 {
                    act(
                        &mut g,
                        Action::PayResolutionMana {
                            payment: [0, 0, 0, 0, 0, 2],
                        },
                    );
                } else {
                    act(&mut g, Action::DeclineResolutionMana);
                }
                tax += 1;
            } else if let Some(action) = actions
                .iter()
                .find(|a| matches!(a, Action::ChooseSearch { .. }))
            {
                act(&mut g, action.clone());
                searched += 1;
            } else {
                choose(&mut g, |a| {
                    matches!(
                        a,
                        Action::Pass
                            | Action::PutTrigger { .. }
                            | Action::FinishStackTargets
                            | Action::FinishSearch
                    )
                });
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        match name {
            "Weather the Storm" => assert_eq!(g.state.players[0].life, 26),
            "Sprouting Vines" => {
                assert_eq!(searched, 2);
                assert_eq!(g.state.players[0].library.len(), 6);
            }
            "Hindering Touch" => {
                assert_eq!(tax, 2);
                assert_eq!(g.object_view(first).zone, Zone::Graveyard);
            }
            "Reaping the Graves" => {
                for id in [a, b] {
                    assert_eq!(g.object_view(id).zone, Zone::Hand);
                }
            }
            "Astral Steel" => {
                assert_eq!(stats(&g, a), (4, 5));
                assert_eq!(stats(&g, b), (3, 4));
            }
            "Scattershot" => {
                for id in [a, b] {
                    assert_eq!(g.object_view(id).damage, 1);
                }
            }
            "Ground Rift" => {
                attack(&mut g, attacker);
                advance(&mut g, |g| g.state.pending == Pending::Blockers);
                for blocker in [a, b] {
                    reject(&mut g, Action::Block { blocker, attacker });
                }
            }
            _ => unreachable!(),
        }
    }
}
