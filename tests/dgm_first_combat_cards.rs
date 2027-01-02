use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn battleshaper_sets_independent_orders_for_either_seats_combat() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let shaper = put(&mut g, P, "Boros Battleshaper", Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Battlefield);
        let foe = put(&mut g, Q, "Hill Giant", Battlefield);
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        assert_eq!(g.actor(), Some(P));
        let mut same = g.clone();
        act(&mut same, target_card(foe));
        act(&mut same, target_card(foe));
        advance(&mut same, |g| g.state.pending == Pending::Attackers);
        if active == Q {
            reject(&mut same, Action::Attack { card: foe });
        }
        act(&mut same, Action::FinishAttackers);
        let mut neither = g.clone();
        act(&mut neither, Action::FinishTargets);
        act(&mut neither, Action::FinishTargets);
        advance(&mut neither, |g| g.state.pending == Pending::Attackers);
        act(&mut neither, Action::FinishAttackers);

        branch(&mut g, target_card(bear));
        branch(&mut g, target_card(shaper));
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        if active == P {
            reject(&mut g, Action::FinishAttackers);
            reject(&mut g, Action::Attack { card: shaper });
            act(&mut g, Action::Attack { card: bear });
            act(&mut g, Action::FinishAttackers);
        } else {
            attack(&mut g, foe);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            reject(&mut g, Action::FinishBlockers);
            reject(
                &mut g,
                Action::Block {
                    blocker: shaper,
                    attacker: foe,
                },
            );
            act(
                &mut g,
                Action::Block {
                    blocker: bear,
                    attacker: foe,
                },
            );
            act(&mut g, Action::FinishBlockers);
        }
    }
}

#[test]
fn carnage_gladiator_charges_either_blocker_and_regenerates_before_combat_damage() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let gladiator = put(&mut g, owner, "Carnage Gladiator", Battlefield);
        let giant = put(&mut g, owner.other(), "Hill Giant", Battlefield);
        let (attacker, blocker) = if owner == P {
            (gladiator, giant)
        } else {
            (giant, gladiator)
        };
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 19);
        assert_eq!(g.state.players[P.index()].life, 20);
        if owner == Q {
            act(&mut g, Action::Pass);
        }
        g.state.players[owner.index()].mana = [0, 0, 1, 1, 0, 1];
        act(&mut g, activation(gladiator, 0));
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 1, 1, 0, 1],
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[owner.index()].mana, [0; 6]);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.object_view(giant).zone, Graveyard);
        assert_eq!(g.object_view(gladiator).zone, Battlefield);
        assert_eq!(g.object_view(gladiator).damage, 0);
        assert!(g.object_view(gladiator).tapped);
        assert!(!g.observe(P).attackers.contains(&gladiator));
        assert!(g.state.blocks.is_empty());
    }
}

fn attack_together(g: &mut Game, first: CardId, second: CardId) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for card in [first, second] {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn gleam_grows_only_declared_attackers_and_bred_offers_one_draw_per_qualifying_hit() {
    let mut g = scenario(P);
    put(&mut g, P, "Bred for the Hunt", Battlefield);
    put(&mut g, P, "Gleam of Battle", Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Battlefield);
    let leader = put(&mut g, P, "Leonin Warleader", Battlefield);
    let idle = put(&mut g, P, "Hill Giant", Battlefield);
    attack_together(&mut g, cub, leader);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let cats: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(cats.len(), 2);
    for card in [cub, leader] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 1);
    }
    for card in [idle, cats[0], cats[1]] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
    }
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 10);
    choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    assert_eq!(g.state.stack.len(), 2);
    for accept in [false, true] {
        passes(&mut g);
        branch(&mut g, Action::ChooseOptional { accept });
    }
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn jelenn_snapshots_the_other_attackers_when_its_trigger_resolves() {
    let mut g = scenario(P);
    let sphinx = put(&mut g, P, "Jelenn Sphinx", Battlefield);
    let leader = put(&mut g, P, "Leonin Warleader", Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Battlefield);
    attack_together(&mut g, sphinx, leader);
    assert!(g.keywords(sphinx).contains(Keywords::FLYING));
    assert!(!g.object_view(sphinx).tapped);
    for bottom in [sphinx, leader] {
        let mut ordered = g.clone();
        let view = ordered.observe(P);
        let id = view
            .waiting_triggers
            .iter()
            .find(|item| item.source().is_some_and(|s| s.id == bottom))
            .unwrap()
            .id;
        branch(&mut ordered, Action::PutTrigger { id });
        advance(&mut ordered, |g| g.state.step == Step::Main2);
        assert_eq!(stats(&ordered, sphinx), (1, 5));
        assert_eq!(stats(&ordered, idle), (2, 2));
        assert_eq!(stats(&ordered, leader), (5, 5));
        assert_eq!(ordered.controlled_token_ids(P).count(), 2);
        for cat in ordered.controlled_token_ids(P) {
            assert_eq!(
                stats(&ordered, cat),
                if bottom == sphinx { (2, 2) } else { (1, 1) }
            );
        }
        ordered.finish_cleanup();
        assert_eq!(stats(&ordered, leader), (4, 4));
    }
}

#[test]
fn gruul_war_chant_needs_two_blockers_only_while_the_enchantment_remains() {
    let mut g = scenario(P);
    let chant = put(&mut g, P, "Gruul War Chant", Battlefield);
    let attacker = put(&mut g, P, "Leonin Warleader", Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Hill Giant", Battlefield));
    assert_eq!(stats(&g, attacker), (4, 4));
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    assert_eq!(stats(&g, attacker), (5, 4));
    assert_eq!(stats(&g, idle), (2, 2));
    assert_eq!(stats(&g, first), (3, 3));
    assert_eq!(g.controlled_token_ids(P).count(), 2);
    for cat in g.controlled_token_ids(P) {
        assert!(g.keywords(cat).contains(Keywords::MENACE));
        assert_eq!(stats(&g, cat), (2, 1));
    }
    let mut gone = g.clone();
    gone.move_object(chant, Hand);
    assert_eq!(stats(&gone, attacker), (4, 4));
    assert!(!gone.keywords(attacker).contains(Keywords::MENACE));
    for game in [&mut g, &mut gone] {
        act(
            game,
            Action::Block {
                blocker: first,
                attacker,
            },
        );
    }
    act(&mut gone, Action::FinishBlockers);
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn haunters_power_reductions_stack_and_follow_current_control() {
    let mut g = scenario(Q);
    let cub = put(&mut g, P, "Bear Cub", Battlefield);
    let first = put(&mut g, Q, "Haunter of Nightveil", Battlefield);
    let second = put(&mut g, Q, "Haunter of Nightveil", Hand);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(stats(&g, cub), (0, 2));
    assert_eq!(stats(&g, first), (3, 4));
    g.change_controller(g.object_ref(second), P);
    assert_eq!(stats(&g, cub), (1, 2));
    assert_eq!(stats(&g, first), (2, 4));
    assert_eq!(stats(&g, second), (2, 4));
    g.move_object(first, Graveyard);
    assert_eq!(stats(&g, cub), (2, 2));
    assert_eq!(stats(&g, second), (3, 4));
}

#[test]
fn master_of_cruelties_strikes_a_blocker_or_leaves_the_unblocked_player_at_one() {
    let mut g = scenario(P);
    let master = put(&mut g, P, "Master of Cruelties", Battlefield);
    let other = put(&mut g, P, "Bear Cub", Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    let mut company = g.clone();
    act(&mut company, Action::Attack { card: other });
    reject(&mut company, Action::Attack { card: master });
    act(&mut g, Action::Attack { card: master });
    reject(&mut g, Action::Attack { card: other });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let mut blocked = g.clone();
    act(
        &mut blocked,
        Action::Block {
            blocker: giant,
            attacker: master,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    assert!(blocked.state.stack.is_empty());
    advance(&mut blocked, |g| g.state.step == Step::FirstStrikeDamage);
    assert_eq!(blocked.object_view(giant).zone, Graveyard);
    assert_eq!(blocked.object_view(master).damage, 0);
    assert_eq!(blocked.state.players[Q.index()].life, 20);
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 1);
    assert_eq!(
        g.observe(P).no_combat_damage_assignment,
        [g.object_ref(master)]
    );
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 1);
    assert!(!g.player_combat_damaged_by(g.object_ref(master), Q));
}
