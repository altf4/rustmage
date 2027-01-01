//! Creatures entering combat, preventing damage, and extra turns.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    ths_green_gold_cards::*,
};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn anthousa_targets_up_to_three_of_her_own_lands_without_giving_them_haste() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Anthousa, Setessan Hero", Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    let foreign = put(&mut g, Q, "Forest", Battlefield);
    let [a, b, c, d] = [(); 4].map(|_| put(&mut g, P, "Forest", Battlefield));
    g.state.objects[c as usize].summoning_sick = true;
    cast(&mut g, growth, Some(Target::Card(hero)));
    let mut zero = g.clone();
    branch(&mut zero, Action::FinishTargets);
    settle(&mut zero);
    assert!(!zero.is_creature(a));
    assert_eq!(stats(&zero, hero), (7, 8));
    reject(&mut g, target(foreign));
    reject(&mut g, target(hero));
    branch(&mut g, target(a));
    reject(&mut g, target(a));
    act(&mut g, target(b));
    act(&mut g, target(c));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    reject(&mut g, target(d));
    passes(&mut g);
    assert_eq!(stats(&g, hero), (4, 5));
    for id in [a, b, c] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(g.has_subtype(id, "Warrior") && g.has_subtype(id, "Forest"));
        assert_eq!(
            g.object_view(id).kinds & (CREATURE_KIND | LAND_KIND),
            CREATURE_KIND | LAND_KIND
        );
    }
    assert!(!g.is_creature(d));
    settle(&mut g);
    let mut combat = g.clone();
    advance(&mut combat, |g| g.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: c });
    branch(&mut combat, Action::Attack { card: a });
    act(&mut g, Action::TapMana { card: b });
    assert!(g.object_view(b).tapped);
    end(&mut g);
    for id in [a, b, c] {
        assert!(!g.is_creature(id));
        assert!(g.has_subtype(id, "Forest") && !g.has_subtype(id, "Warrior"));
    }
}

#[test]
fn warriors_lesson_rewards_combat_hits_on_players_only_and_the_hearth_prevents_them() {
    let mut g = scenario(P);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Battlefield));
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    let lesson = put(&mut g, P, "Warriors' Lesson", Hand);
    let hearth = put(&mut g, Q, "Defend the Hearth", Hand);
    let mut none = g.clone();
    announce(&mut none, lesson, &[]);
    settle(&mut none);
    attackers(&mut none, &[a]);
    advance(&mut none, |g| g.state.step == Step::EndCombat);
    assert_eq!(none.hand_count(P), 0);
    act(&mut g, Action::AnnounceCast { card: lesson });
    reject(&mut g, target(other));
    act(&mut g, target(a));
    act(&mut g, target(b));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    attackers(&mut g, &[a, b]);
    let mut prevented = g.clone();
    act(&mut prevented, Action::Pass);
    prevented.state.players[Q.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut prevented, hearth, None);
    settle(&mut prevented);
    advance(&mut prevented, |g| g.state.pending == Pending::Blockers);
    act(&mut prevented, block(other, b));
    act(&mut prevented, Action::FinishBlockers);
    advance(&mut prevented, |g| g.state.step == Step::EndCombat);
    assert_eq!(prevented.object_view(b).zone, Graveyard);
    assert_eq!(prevented.object_view(other).damage, 2);
    assert_eq!(prevented.state.players[Q.index()].life, 20);
    assert_eq!(prevented.hand_count(P), 0);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.hand_count(P), 2);
    assert_eq!(g.state.players[Q.index()].life, 16);
    end(&mut g);
    end(&mut g);
    advance(&mut g, |g| g.state.step == Step::Main1);
    let hand = g.hand_count(P);
    attackers(&mut g, &[a, b]);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.hand_count(P), hand);
    assert_eq!(g.state.players[Q.index()].life, 12);
}

#[test]
fn a_lesson_grants_the_draw_to_the_creatures_controller_when_it_hits() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let lesson = put(&mut g, Q, "Warriors' Lesson", Hand);
    let borrow = put(&mut g, P, "Act of Treason", Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, lesson, Some(Target::Card(bear)));
    settle(&mut g);
    cast(&mut g, borrow, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).controller, P);
    attackers(&mut g, &[bear]);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.hand_count(Q), 0);
    end(&mut g);
    assert_eq!(g.object_view(bear).controller, Q);
}

#[test]
fn a_lesson_triggers_twice_for_double_strike_but_never_for_hitting_a_walker() {
    for (hit_player, prevent) in [(true, false), (false, false), (false, true)] {
        let mut g = scenario(P);
        let champion = put(&mut g, P, "Iroas's Champion", Battlefield);
        let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 8);
        let defender = g.object_ref(walker);
        let lesson = put(&mut g, P, "Warriors' Lesson", Hand);
        announce(&mut g, lesson, &[Target::Card(champion)]);
        settle(&mut g);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        let attack = if hit_player {
            Action::Attack { card: champion }
        } else {
            Action::AttackPlaneswalker {
                card: champion,
                defender,
            }
        };
        act(&mut g, attack);
        act(&mut g, Action::FinishAttackers);
        if prevent {
            let hearth = put(&mut g, Q, "Defend the Hearth", Hand);
            act(&mut g, Action::Pass);
            g.state.players[Q.index()].mana = [0, 0, 0, 0, 1, 1];
            cast(&mut g, hearth, None);
            settle(&mut g);
        }
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert_eq!(g.hand_count(P), if hit_player { 2 } else { 0 });
        assert_eq!(
            g.state.players[Q.index()].life,
            if hit_player { 16 } else { 20 }
        );
        assert_eq!(
            g.counter_count(walker, CounterKind::Loyalty),
            if hit_player { 8 } else { 4 }
        );
    }
}

#[test]
fn the_hearth_stops_trample_over_a_blocker_without_preventing_either_creatures_damage() {
    let mut g = scenario(Q);
    let attacker = put(&mut g, Q, "Polis Crusher", Battlefield);
    let blocker = put(&mut g, P, "Bear Cub", Battlefield);
    let hearth = put(&mut g, P, "Defend the Hearth", Hand);
    attackers(&mut g, &[attacker]);
    passes(&mut g);
    act(&mut g, block(blocker, attacker));
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut g, hearth, None);
    settle(&mut g);
    passes(&mut g);
    branch(
        &mut g,
        Action::AssignDamage {
            target: Target::Card(blocker),
            amount: 2,
        },
    );
    assert_eq!(g.object_view(blocker).zone, Graveyard);
    assert_eq!(g.object_view(attacker).damage, 2);
    assert_eq!(g.state.players[P.index()].life, 20);
}

#[test]
fn a_piper_cannot_force_an_illegal_block_and_the_helm_still_allows_walls() {
    let mut g = scenario(P);
    let piper = put(&mut g, P, "Satyr Piper", Battlefield);
    let helm = put(&mut g, P, "Prowler's Helm", Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Battlefield);
    let defender = put(&mut g, Q, "Sylvan Caryatid", Battlefield);
    let ordinary = put(&mut g, Q, "Bear Cub", Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 5];
    activate(&mut g, helm, 0, &[attacker]);
    settle(&mut g);
    assert_eq!(
        g.object_view(helm).attached_to,
        Some(g.object_ref(attacker))
    );
    activate(&mut g, piper, 0, &[attacker]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    for blocker in [None, Some("Wall of Wood"), Some("Universal Automaton")] {
        let mut c = g.clone();
        let wall = blocker.map(|name| put(&mut c, Q, name, Battlefield));
        attackers(&mut c, &[attacker]);
        passes(&mut c);
        reject(&mut c, block(defender, attacker));
        reject(&mut c, block(ordinary, attacker));
        if let Some(wall) = wall {
            reject(&mut c, Action::FinishBlockers);
            branch(&mut c, block(wall, attacker));
        }
        branch(&mut c, Action::FinishBlockers);
    }
}

#[test]
fn daxos_restricts_large_blockers_and_only_casts_the_exact_hit_this_turn() {
    let mut g = scenario(P);
    let daxos = put(&mut g, P, "Daxos of Meletis", Battlefield);
    let big = put(&mut g, Q, "Hill Giant", Battlefield);
    let small = put(&mut g, Q, "Bear Cub", Battlefield);
    let draw = put(&mut g, Q, "Divination", Library);
    attackers(&mut g, &[daxos]);
    passes(&mut g);
    reject(&mut g, block(big, daxos));
    let mut stopped = g.clone();
    branch(&mut stopped, block(small, daxos));
    act(&mut stopped, Action::FinishBlockers);
    advance(&mut stopped, |g| g.state.step == Step::EndCombat);
    assert_eq!(stopped.object_view(draw).zone, Library);
    let mut land = g.clone();
    let forest = put(&mut land, Q, "Forest", Library);
    act(&mut land, Action::FinishBlockers);
    advance(&mut land, |g| g.state.step == Step::Main2);
    assert_eq!(land.object_view(forest).zone, Exile);
    assert_eq!(land.state.players[P.index()].life, 20);
    reject(&mut land, Action::PlayLand { card: forest });
    reject(&mut land, Action::AnnounceExile { card: forest });
    let mut empty = g.clone();
    for id in empty.state.players[Q.index()].library.clone() {
        empty.move_object(id, Graveyard);
    }
    assert!(empty.state.players[Q.index()].library.is_empty());
    act(&mut empty, Action::FinishBlockers);
    advance(&mut empty, |g| g.state.step == Step::Main2);
    assert_eq!(empty.state.players[P.index()].life, 20);
    assert!(empty.outcome().is_none());
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.object_view(draw).zone, Exile);
    assert_eq!(g.state.players[P.index()].life, 23);
    let action = Action::AnnounceExile { card: draw };
    reject(&mut g, action.clone());
    advance(&mut g, |g| g.state.step == Step::Main2);
    g.state.players[P.index()].mana = [0, 0, 0, 3, 0, 0];
    let mut stale = g.clone();
    stale.move_object(draw, Graveyard);
    stale.move_object(draw, Exile);
    reject(&mut stale, action.clone());
    let mut expired = g.clone();
    end(&mut expired);
    end(&mut expired);
    advance(&mut expired, |g| g.state.step == Step::Main1);
    expired.state.players[P.index()].mana = [0, 0, 0, 3, 0, 0];
    reject(&mut expired, action.clone());
    g.move_object(daxos, Graveyard);
    branch(&mut g, action);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.hand_count(P), 2);
}

#[test]
fn medomai_earns_a_turn_but_cannot_attack_during_it() {
    let mut g = scenario(Q);
    let sphinx = put(&mut g, Q, "Medomai the Ageless", Battlefield);
    assert!(g.keywords(sphinx).contains(Keywords::FLYING));
    attackers(&mut g, &[sphinx]);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[P.index()].life, 16);
    end(&mut g);
    assert_eq!(g.state.active, Q);
    assert!(!g.object_view(sphinx).tapped);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: sphinx });
    branch(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    end(&mut g);
    assert_eq!(g.state.active, P);
}

#[test]
fn a_double_striking_medomai_creates_two_separate_extra_turns() {
    let mut g = scenario(P);
    let sphinx = put(&mut g, P, "Medomai the Ageless", Battlefield);
    let double = put(&mut g, P, "Double Cleave", Hand);
    cast(&mut g, double, Some(Target::Card(sphinx)));
    settle(&mut g);
    attackers(&mut g, &[sphinx]);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 12);
    for _ in 0..2 {
        end(&mut g);
        assert_eq!(g.state.active, P);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        reject(&mut g, Action::Attack { card: sphinx });
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.step == Step::Main2);
    }
    end(&mut g);
    assert_eq!(g.state.active, Q);
}

#[test]
fn the_prophet_untaps_creatures_and_lands_and_grants_only_creature_timing() {
    let mut g = scenario(P);
    let prophet = put(&mut g, P, "Prophet of Kruphix", Battlefield);
    let acolyte = put(&mut g, P, "Karametra's Acolyte", Battlefield);
    let land = put(&mut g, P, "Forest", Battlefield);
    let gear = put(&mut g, P, "Prowler's Helm", Battlefield);
    let bestow = put(&mut g, P, "Leafcrown Dryad", Hand);
    for id in [prophet, acolyte, land, gear] {
        g.state.objects[id as usize].tapped = true;
    }
    end(&mut g);
    for id in [prophet, acolyte, land] {
        assert!(!g.object_view(id).tapped);
    }
    assert!(g.object_view(gear).tapped);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 3];
    let creature = Action::AnnounceCast { card: bestow };
    let aura = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(bestow),
        face: CastFace::Bestow,
        cost: ManaCost::with_symbols(3, &[ChoiceColor::Green]),
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut g, aura);
    let mut lost = g.clone();
    lost.move_object(prophet, Graveyard);
    reject(&mut lost, creature.clone());
    branch(&mut g, creature);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bestow).zone, Battlefield);
    assert!(g.object_view(bestow).is_creature());
}

#[test]
fn singer_forces_only_a_legal_enemy_then_shrinks_each_current_attacker() {
    let mut g = scenario(Q);
    let singer = put(&mut g, P, "Shipwreck Singer", Battlefield);
    assert!(g.keywords(singer).contains(Keywords::FLYING));
    let forced = put(&mut g, Q, "Bear Cub", Battlefield);
    let willing = put(&mut g, Q, "Hill Giant", Battlefield);
    let resting = put(&mut g, Q, "Nessian Courser", Battlefield);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, ability(singer, 0));
    reject(&mut g, target(singer));
    aim(&mut g, Target::Card(forced));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: willing });
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: forced });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    activate(&mut g, singer, 1, &[]);
    settle(&mut g);
    assert!(g.object_view(singer).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, forced), (1, 1));
    assert_eq!(stats(&g, willing), (2, 2));
    assert_eq!(stats(&g, resting), (3, 3));
    advance(&mut g, |g| g.state.step == Step::Main2);
    end(&mut g);
    assert_eq!(stats(&g, forced), (2, 2));
    assert_eq!(stats(&g, willing), (3, 3));
}
