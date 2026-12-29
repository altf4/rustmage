use super::*;
use crate::support::{put, reject, scenario, stats};
const PAIRS: [[u8; 2]; 6] = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
fn target(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
}

#[test]
fn loreholds_six_choices_apply_to_the_creatures_present_at_each_step_and_to_independent_players() {
    let p = Player::P0;
    for (mode, parts) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let cost = put(&mut g, p, "Island", Zone::Battlefield);
        let command = put(&mut g, p, "Lorehold Command", Zone::Hand);
        let targets = if parts.contains(&2) {
            vec![Target::Player(p.other()), Target::Player(p)]
        } else {
            vec![]
        };
        begin_cast(&mut g, command, Some(mode as u16), None, &targets);
        if parts.contains(&3) {
            reach(&mut g, |g| {
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::Sacrifice { .. }))
            });
            let object = g.object_ref(cost);
            checked(&mut g, Action::Sacrifice { object });
        }
        finish(&mut g);
        let spirits = factory(&g, p, 5472);
        assert_eq!(spirits.len(), usize::from(parts.contains(&0)));
        let boost = parts.contains(&1);
        assert_eq!(stats(&g, ally), (2 + i128::from(boost), 2));
        assert_eq!(
            g.keywords(ally)
                .contains(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
            boost
        );
        for s in spirits {
            assert_eq!((s.power, s.toughness), (3 + i128::from(boost), 2));
            assert_eq!(
                s.keywords
                    .contains(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                boost
            );
        }
        assert_eq!(
            (
                g.state.players[p.index()].life,
                g.state.players[p.other().index()].life
            ),
            if parts.contains(&2) {
                (23, 17)
            } else {
                (20, 20)
            }
        );
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if parts.contains(&3) { 2 } else { 0 }
        );
        assert_eq!(
            g.object_view(cost).zone,
            if parts.contains(&3) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn prismaris_six_pairs_preserve_all_targets_and_the_selected_player_owns_the_draw_discard_or_treasure()
 {
    let p = Player::P1;
    let q = p.other();
    for (mode, parts) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(p);
        let artifact = put(&mut g, q, "Short Bow", Zone::Battlefield);
        let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let hand = ["Island", "Mountain"].map(|n| put(&mut g, q, n, Zone::Hand));
        let spell = put(&mut g, p, "Prismari Command", Zone::Hand);
        let ts: Vec<_> = parts
            .iter()
            .map(|x| match x {
                0 => Target::Card(own),
                1 | 2 => Target::Player(q),
                3 => Target::Card(artifact),
                _ => unreachable!(),
            })
            .collect();
        begin_cast(&mut g, spell, Some(mode as u16), None, &ts);
        if parts.contains(&1) {
            reach(&mut g, |g| {
                g.legal_actions()
                    .contains(&Action::Discard { card: hand[0] })
            });
            assert_eq!(g.actor(), Some(q));
            assert!(g.observe(p).actions.is_empty());
            for id in hand {
                checked(&mut g, Action::Discard { card: id });
            }
        }
        finish(&mut g);
        assert_eq!(
            g.object_view(own).damage,
            if parts.contains(&0) { 2 } else { 0 }
        );
        assert_eq!(
            g.state.players[q.index()].cards_drawn_this_turn,
            if parts.contains(&1) { 2 } else { 0 }
        );
        assert_eq!(
            g.state.players[q.index()].cards_discarded_this_turn,
            if parts.contains(&1) { 2 } else { 0 }
        );
        assert_eq!(factory(&g, q, 5302).len(), usize::from(parts.contains(&2)));
        assert!(factory(&g, p, 5302).is_empty());
        assert_eq!(
            g.object_view(artifact).zone,
            if parts.contains(&3) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn quandrixs_six_pairs_keep_the_spell_counter_and_target_players_graveyard_independent() {
    let p = Player::P1;
    let q = p.other();
    for (mode, parts) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(q);
        let bounce = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let creature = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
        let own = put(&mut g, p, "Shock", Zone::Graveyard);
        let yard = ["Mountain", "Divination", "Island"].map(|n| put(&mut g, q, n, Zone::Graveyard));
        let artifact = put(&mut g, q, "Short Bow", Zone::Hand);
        let command = put(&mut g, p, "Quandrix Command", Zone::Hand);
        begin_cast(&mut g, artifact, None, None, &[]);
        priority(&mut g, p);
        act(&mut g, Action::AnnounceCast { card: command });
        act(&mut g, Action::ChooseMode { mode: mode as u16 });
        for part in parts {
            match part {
                0 => target(&mut g, Target::Card(bounce)),
                1 => target(&mut g, Target::Spell(artifact)),
                2 => target(&mut g, Target::Card(creature)),
                3 => {
                    target(&mut g, Target::Player(q));
                    reject(
                        &mut g,
                        Action::ChooseTarget {
                            target: Target::Card(own),
                        },
                    );
                    for id in yard {
                        target(&mut g, Target::Card(id));
                    }
                }
                _ => unreachable!(),
            }
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        finish(&mut g);
        assert_eq!(
            g.object_view(bounce).zone,
            if parts.contains(&0) {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(artifact).zone,
            if parts.contains(&1) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.counter_count(creature, CounterKind::PlusOne),
            if parts.contains(&2) { 2 } else { 0 }
        );
        for id in yard {
            assert_eq!(
                g.object_view(id).zone,
                if parts.contains(&3) {
                    Zone::Library
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    }
}

#[test]
fn silverquills_six_pairs_enforce_graveyard_cap_opponent_sacrifice_choice_and_temporary_growth() {
    let p = Player::P0;
    let q = p.other();
    for (mode, parts) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(p);
        let grow = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let cheap = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let high = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let enemy = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let command = put(&mut g, p, "Silverquill Command", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: command });
        act(&mut g, Action::ChooseMode { mode: mode as u16 });
        for part in parts {
            match part {
                0 => target(&mut g, Target::Card(grow)),
                1 => {
                    reject(
                        &mut g,
                        Action::ChooseTarget {
                            target: Target::Card(high),
                        },
                    );
                    target(&mut g, Target::Card(cheap));
                }
                2 => target(&mut g, Target::Player(p)),
                3 => {
                    reject(
                        &mut g,
                        Action::ChooseTarget {
                            target: Target::Player(p),
                        },
                    );
                    target(&mut g, Target::Player(q));
                }
                _ => unreachable!(),
            }
        }
        pay(&mut g);
        if parts.contains(&3) {
            reach(&mut g, |g| {
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::Sacrifice { .. }))
            });
            assert_eq!(g.actor(), Some(q));
            let object = g.object_ref(enemy);
            checked(&mut g, Action::Sacrifice { object });
        }
        finish(&mut g);
        assert_eq!(
            stats(&g, grow),
            if parts.contains(&0) { (6, 6) } else { (3, 3) }
        );
        assert_eq!(
            g.keywords(grow).contains(Keywords::FLYING),
            parts.contains(&0)
        );
        assert_eq!(
            g.object_view(cheap).zone,
            if parts.contains(&1) {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.object_view(high).zone, Zone::Graveyard);
        assert_eq!(
            g.state.players[p.index()].life,
            20 - i128::from(parts.contains(&2))
        );
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(parts.contains(&2))
        );
        assert_eq!(
            g.object_view(enemy).zone,
            if parts.contains(&3) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    }
}

#[test]
fn the_optional_shadrix_trigger_uses_distinct_players_and_exposes_every_ordering_of_the_benefits() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Shadrix Silverquill", Zone::Battlefield);
    let enemy = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    assert!(
        g.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
    );
    reach(&mut g, |g| matches!(g.state.pending, Pending::Modes { .. }));
    let modes: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::ChooseMode { .. }))
        .collect();
    assert_eq!(modes.len(), 4);
    let mut none = 0;
    let mut observed = std::collections::BTreeSet::new();
    for mode in modes {
        let mut selected = g.clone();
        checked(&mut selected, mode);
        if !matches!(selected.state.pending, Pending::Targets { .. }) {
            assert!(selected.state.stack.is_empty());
            finish(&mut selected);
            none += 1;
            assert!(factory(&selected, p, 8984).is_empty());
            assert_eq!(selected.state.players[q.index()].life, 20);
            continue;
        }
        for first in [p, q] {
            let mut b = selected.clone();
            target(&mut b, Target::Player(first));
            reject(
                &mut b,
                Action::ChooseTarget {
                    target: Target::Player(first),
                },
            );
            target(&mut b, Target::Player(first.other()));
            finish(&mut b);
            let result = [(p, dragon), (q, enemy)].map(|(who, creature)| {
                let token = !factory(&b, who, 8984).is_empty();
                let draw = b.state.players[who.index()].cards_drawn_this_turn == 1;
                let counter = b.counter_count(creature, CounterKind::PlusOne) == 1;
                assert_eq!(b.state.players[who.index()].life, 20 - i128::from(draw));
                assert_eq!(
                    usize::from(token) + usize::from(draw) + usize::from(counter),
                    1
                );
                if token {
                    0
                } else if draw {
                    1
                } else {
                    2
                }
            });
            assert_ne!(result[0], result[1]);
            assert!(observed.insert(result));
        }
    }
    assert_eq!(none, 1);
    assert_eq!(observed.len(), 6);
}

#[test]
fn magma_opus_preserves_divided_damage_and_independent_taps_when_one_recipient_leaves() {
    let p = Player::P0;
    let q = p.other();
    let mut base = scenario(p);
    let body = put(&mut base, q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut base, q, "Forest", Zone::Battlefield);
    let other = put(&mut base, q, "Mountain", Zone::Battlefield);
    let spell = put(&mut base, p, "Magma Opus", Zone::Hand);
    for damage in [false, true] {
        let mut g = base.clone();
        act(&mut g, Action::AnnounceCast { card: spell });
        if damage {
            target(&mut g, Target::Card(body));
            target(&mut g, Target::Player(q));
        }
        act(&mut g, Action::FinishTargets);
        reject(&mut g, Action::FinishTargets);
        target(&mut g, Target::Card(land));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        target(&mut g, Target::Card(other));
        if damage {
            reject(&mut g, Action::AllocateTargetAmount { amount: 4 });
            act(&mut g, Action::AllocateTargetAmount { amount: 1 });
            act(&mut g, Action::AllocateTargetAmount { amount: 3 });
        }
        pay(&mut g);
        if damage {
            let mut partial = g.clone();
            let leave = put(&mut partial, p, "Unsummon", Zone::Hand);
            begin_cast(&mut partial, leave, None, None, &[Target::Card(body)]);
            finish(&mut partial);
            assert_eq!(partial.state.players[q.index()].life, 17);
            assert_eq!(factory(&partial, p, 8983).len(), 1);
        }
        finish(&mut g);
        assert_eq!(g.object_view(body).damage, i128::from(damage));
        assert_eq!(g.state.players[q.index()].life, 20 - 3 * i128::from(damage));
        assert!(g.object_view(land).tapped && g.object_view(other).tapped);
        assert_eq!(factory(&g, p, 8983).len(), 1);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    }
    for u in 0..=2 {
        let mut g = base.clone();
        g.state.players[p.index()].mana = [0, u, 0, 2 - u, 0, 0];
        act(&mut g, ability(spell, 0));
        if matches!(g.state.pending, Pending::ActivationCost { .. }) {
            choose(&mut g, |a| matches!(a, Action::ChooseActivationCost { .. }));
        }
        pay(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        finish(&mut g);
        assert_eq!(factory(&g, p, 5302).len(), 1);
        assert!(factory(&g, p, 8983).is_empty());
    }
}
