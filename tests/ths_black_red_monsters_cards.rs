//! One designation, paid activations and the five distinct triggered effects.
use crate::{
    flows::{advance, announce_activation, attack},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn monstrous(g: &mut Game, source: CardId, payment: Mana, count: u64) {
    let controller = g.object_view(source).controller;
    if controller != g.state.priority {
        act(g, Action::Pass);
    }
    announce_activation(g, source, 0);
    let mut wrong = payment;
    let color = if payment[2] > 0 { 2 } else { 3 };
    wrong[color] -= 1;
    wrong[5] += 1;
    reject(g, Action::PayCosts { payment: wrong });
    branch(g, Action::PayCosts { payment });
    passes(g);
    assert!(g.object_view(source).monstrous);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), count);
}

#[test]
fn hythonia_destroys_both_sides_non_gorgons_except_regenerated_and_indestructible_creatures() {
    let mut g = scenario(P);
    let queen = put(&mut g, P, "Hythonia the Cruel", Battlefield);
    assert_eq!(stats(&g, queen), (4, 6));
    assert!(g.keywords(queen).contains(Keywords::DEATHTOUCH));
    let gorgon = put(&mut g, Q, "Keepsake Gorgon", Battlefield);
    let changeling = put(&mut g, Q, "Universal Automaton", Battlefield);
    let colossus = put(&mut g, Q, "Darksteel Colossus", Battlefield);
    let ordinary = [P, Q].map(|owner| put(&mut g, owner, "Bear Cub", Battlefield));
    let skeleton = put(&mut g, P, "Asphodel Wanderer", Battlefield);
    announce_activation(&mut g, skeleton, 0);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 2],
        },
    );
    settle(&mut g);
    monstrous(&mut g, queen, [0, 0, 2, 0, 0, 6], 3);
    assert_eq!(stats(&g, queen), (7, 9));
    assert_eq!(g.state.stack.len(), 1);
    let mut gone = g.clone();
    gone.move_object(queen, Exile);
    for child in [&mut g, &mut gone] {
        settle(child);
        for id in ordinary {
            assert_eq!(child.object_view(id).zone, Graveyard);
        }
        for id in [gorgon, changeling, colossus, skeleton] {
            assert!(child.on_battlefield(id));
        }
        assert!(child.object_view(skeleton).tapped);
    }
    assert!(g.on_battlefield(queen));
}

#[test]
fn keepsake_gorgon_needs_an_opposing_non_gorgon_for_the_trigger_only() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Keepsake Gorgon", Battlefield);
    assert_eq!(stats(&g, source), (2, 5));
    assert!(g.keywords(source).contains(Keywords::DEATHTOUCH));
    let friend = put(&mut g, P, "Bear Cub", Battlefield);
    let gorgon = put(&mut g, Q, "Hythonia the Cruel", Battlefield);
    let mut none = g.clone();
    monstrous(&mut none, source, [0, 0, 2, 0, 0, 5], 1);
    assert_eq!(stats(&none, source), (3, 6));
    assert!(none.state.stack.is_empty());
    let victim = put(&mut g, Q, "Bear Cub", Battlefield);
    monstrous(&mut g, source, [0, 0, 2, 0, 0, 5], 1);
    for id in [friend, gorgon, source] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(victim));
    let mut ours = g.clone();
    ours.change_controller(ours.object_ref(victim), P);
    settle(&mut ours);
    assert!(ours.on_battlefield(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
    assert!(g.on_battlefield(gorgon));
}

#[test]
fn swallower_collects_lands_in_active_player_order_then_sacrifices_them_together() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let source = put(&mut g, P, "Ember Swallower", Battlefield);
        let first = ["Plains", "Island", "Forest", "Swamp"]
            .map(|name| put(&mut g, active, name, Battlefield));
        let second =
            ["Mountain", "Forest"].map(|name| put(&mut g, active.other(), name, Battlefield));
        assert_eq!(stats(&g, source), (4, 5));
        monstrous(&mut g, source, [0, 0, 0, 2, 0, 5], 3);
        assert_eq!(stats(&g, source), (7, 8));
        passes(&mut g);
        for invalid in [source, second[0]] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::Sacrifice { object });
        }
        for id in [first[3], first[0], first[1], second[1], second[0]] {
            assert!(
                first
                    .iter()
                    .chain(&second)
                    .all(|&land| g.on_battlefield(land))
            );
            assert_eq!(g.actor(), Some(g.object_view(id).controller));
            let object = g.object_ref(id);
            branch(&mut g, Action::Sacrifice { object });
        }
        settle(&mut g);
        for id in first.into_iter().chain(second) {
            assert_eq!(
                g.object_view(id).zone,
                if id == first[2] {
                    Battlefield
                } else {
                    Graveyard
                }
            );
        }
    }
}

#[test]
fn cyclops_can_pay_twice_but_tramples_with_only_three_added_counters() {
    let mut g = scenario(P);
    let cyclops = put(&mut g, P, "Ill-Tempered Cyclops", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, cyclops), (3, 3));
    assert!(g.has_subtype(cyclops, "Cyclops"));
    assert!(g.keywords(cyclops).contains(Keywords::TRAMPLE));
    for _ in 0..2 {
        g.state.players[P.index()].mana = [8; 6];
        monstrous(&mut g, cyclops, [0, 0, 0, 1, 0, 5], 3);
        assert_eq!(stats(&g, cyclops), (6, 6));
        assert!(g.state.stack.is_empty());
    }
    attack(&mut g, cyclops);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: cyclops,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.damage_assignment_range().unwrap().minimum, 2);
    branch(
        &mut g,
        Action::AssignDamage {
            target: Target::Card(blocker),
            amount: 2,
        },
    );
    assert_eq!(g.object_view(blocker).zone, Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 16);
}

#[test]
fn stoneshock_checks_who_controls_each_nonflyer_at_block_declaration() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let giant = put(&mut g, owner, "Stoneshock Giant", Battlefield);
        let attacker = put(&mut g, P, "Hill Giant", Battlefield);
        assert_eq!(stats(&g, giant), (5, 4));
        monstrous(&mut g, giant, [0, 0, 0, 2, 0, 6], 3);
        settle(&mut g);
        assert_eq!(stats(&g, giant), (8, 7));
        let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
        let flyer = put(&mut g, Q, "Wind Drake", Battlefield);
        assert_eq!(g.combat_restricted(attacker, false), owner == Q);
        let mut cleared = g.clone();
        cleared.finish_cleanup();
        assert!(!cleared.combat_restricted(blocker, false));
        attack(&mut g, attacker);
        advance(&mut g, |s| s.state.pending == Pending::Blockers);
        let block = Action::Block { blocker, attacker };
        if owner == P {
            reject(&mut g, block.clone());
            g.state.objects[blocker as usize].gained_keywords = Keywords::FLYING;
        }
        branch(&mut g, block);
        branch(
            &mut g,
            Action::Block {
                blocker: flyer,
                attacker,
            },
        );
    }
}

#[test]
fn stormbreath_can_attack_immediately_and_white_cannot_target_or_block_it() {
    let mut g = scenario(P);
    let dragon = put(&mut g, P, "Stormbreath Dragon", Hand);
    let white = put(&mut g, Q, "Serra Angel", Battlefield);
    let blue = put(&mut g, Q, "Wind Drake", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    cast(&mut g, dragon, None);
    settle(&mut g);
    assert_eq!(stats(&g, dragon), (4, 4));
    assert!(
        g.keywords(dragon).contains(
            Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::PROTECTION_WHITE)
        )
    );
    let mut aura = g.clone();
    let pacifism = put(&mut aura, P, "Pacifism", Hand);
    act(&mut aura, Action::AnnounceCast { card: pacifism });
    reject(
        &mut aura,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    aim(&mut aura, Target::Card(blue));
    attack(&mut g, dragon);
    advance(&mut g, |s| s.state.pending == Pending::Blockers);
    for blocker in [white, bear] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: dragon,
            },
        );
    }
    branch(
        &mut g,
        Action::Block {
            blocker: blue,
            attacker: dragon,
        },
    );
}

#[test]
fn stormbreath_counts_the_opponents_hand_at_trigger_resolution_without_revealing_it() {
    for cards_left in [0, 2] {
        let mut g = scenario(P);
        let dragon = put(&mut g, P, "Stormbreath Dragon", Battlefield);
        let remaining: Vec<_> = (0..cards_left)
            .map(|_| put(&mut g, Q, "Forest", Hand))
            .collect();
        let shock = put(&mut g, Q, "Shock", Hand);
        monstrous(&mut g, dragon, [0, 0, 0, 2, 0, 5], 3);
        assert_eq!(stats(&g, dragon), (7, 7));
        assert_eq!(g.state.stack.len(), 1);
        act(&mut g, Action::Pass);
        cast(&mut g, shock, Some(Target::Player(P)));
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].life, 18);
        assert_eq!(g.state.players[Q.index()].life, 20 - cards_left);
        assert!(g.observe(P).known_hand.is_empty());
        assert!(
            !g.observe(P)
                .objects
                .iter()
                .any(|o| remaining.contains(&o.id))
        );
    }
}
