//! Combat reflexive costs, damage prevention, lasting land types and named payments.
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, choose_targets, resolve,
};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn anointer_payments_create_separate_triggers_for_the_exact_attacker() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let angel = put(&mut g, owner, "Anointer of Valor", Zone::Battlefield);
        assert!(g.keywords(angel).contains(Keywords::FLYING));
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        attack(&mut g, attacker);
        let payment = [0, 0, 0, 0, 0, 3];
        g.state.players[owner.index()].mana = payment;
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(owner));
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineResolutionMana);
        resolve(&mut skip);
        assert_eq!(stats(&skip, attacker), (2, 2));
        apply_raw_and_index(&mut g, Action::PayResolutionMana { payment });
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(stats(&g, attacker), (2, 2));
        let mut new_object = g.clone();
        new_object.move_object(attacker, Zone::Hand);
        new_object.move_object(attacker, Zone::Battlefield);
        resolve(&mut new_object);
        assert_eq!(stats(&new_object, attacker), (2, 2));
        resolve(&mut g);
        assert_eq!(g.counter_count(attacker, CounterKind::PlusOne), 1);
        assert_eq!(stats(&g, angel), (3, 5));
    }
}

#[test]
fn cyclopean_giant_changes_one_land_until_that_land_leaves() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Cyclopean Giant", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let other = put(&mut g, P, "Forest", Zone::Battlefield);
    g.move_object(giant, Zone::Graveyard);
    g.prepare_triggers();
    choose_targets(&mut g, &[Target::Card(land)]);
    let mut fizzles = g.clone();
    fizzles.move_object(land, Zone::Hand);
    resolve(&mut fizzles);
    assert_eq!(fizzles.object_view(giant).zone, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
    assert!(g.has_subtype(land, "Swamp") && !g.has_subtype(land, "Forest"));
    assert!(g.has_subtype(other, "Forest") && !g.has_subtype(other, "Swamp"));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(g.has_subtype(land, "Swamp"));
    g.move_object(land, Zone::Hand);
    g.move_object(land, Zone::Battlefield);
    assert!(g.has_subtype(land, "Forest") && !g.has_subtype(land, "Swamp"));
}

#[test]
fn spiritualist_answers_spells_and_abilities_on_friendly_clerics() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Daru Spiritualist", Zone::Battlefield);
    let friendly = put(&mut g, P, "Soul Warden", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Soul Warden", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let pinger = put(&mut g, P, "Thornwind Faeries", Zone::Battlefield);
    pay_activation(&mut g, pinger, 0, [0; 6], Some(Target::Card(friendly)));
    resolve(&mut g);
    assert_eq!(stats(&g, friendly), (1, 3));
    assert_eq!(g.object_view(friendly).damage, 1);
    assert_eq!(stats(&g, source), (1, 1));
    g.state.players[P.index()].mana = [8; 6];
    for target in [source, bear, enemy] {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(target)));
        resolve(&mut g);
        assert_eq!(g.on_battlefield(target), target == source);
    }
    assert_eq!(stats(&g, source), (1, 3));
    assert_eq!(g.object_view(source).damage, 2);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (1, 1));
}

#[test]
fn shieldmage_covers_all_artifact_creatures_including_later_arrivals() {
    let mut g = scenario(P);
    let flyer = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(flyer)));
    let shield = play(&mut g, "Ethersworn Shieldmage");
    resolve(&mut g);
    assert!(g.keywords(shield).contains(Keywords::FLASH));
    let late = play(&mut g, "Ornithopter");
    resolve(&mut g);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    for target in [shield, late, bear] {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(target)));
        resolve(&mut g);
    }
    for id in [shield, late, flyer] {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).damage, 0);
    }
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn haze_frog_can_flash_in_and_deals_its_own_combat_damage() {
    let mut g = scenario(P);
    let frog = put(&mut g, Q, "Haze Frog", Zone::Hand);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [first, second] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    g.state.players[Q.index()].mana = [8; 6];
    cast(&mut g, frog, None);
    resolve(&mut g);
    assert!(g.keywords(frog).contains(Keywords::FLASH));
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(
        &mut g,
        Action::Block {
            attacker: first,
            blocker: frog,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert!(g.on_battlefield(frog));
    assert_eq!(g.object_view(frog).damage, 0);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn scrabbler_can_recover_from_either_graveyard_only_if_madness_was_paid() {
    let mut g = scenario(P);
    let name = "Grave Scrabbler";
    let target = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    play(&mut g, name);
    resolve(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    for owner in [P, Q] {
        let mut g = scenario(P);
        let target = put(&mut g, owner, "Grizzly Bears", Zone::Graveyard);
        let wrong = put(&mut g, owner, "Swamp", Zone::Graveyard);
        let spell = put(&mut g, P, "Seize the Spoils", Zone::Hand);
        let id = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        let payment = [0, 0, 1, 0, 0, 1];
        g.state.players[P.index()].mana = payment;
        pass_pair(&mut g);
        let object = g.object_ref(id);
        act(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        act(&mut g, Action::PayCosts { payment });
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Madness
        );
        pass_pair(&mut g);
        assert!(g.on_battlefield(id));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        choose_targets(&mut g, &[Target::Card(target)]);
        pass_pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        resolve(&mut decline);
        assert_eq!(decline.object_view(target).zone, Zone::Graveyard);
        act(&mut g, Action::ChooseOptional { accept: true });
        resolve(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Hand);
        assert_eq!(g.object_view(target).owner, owner);
    }
}

#[test]
fn skoas_grandeur_spends_a_namesake_and_two_mountains() {
    let mut g = scenario(P);
    let name = "Skoa, Embermage";
    let skoa = play(&mut g, name);
    triggered(&mut g, &[Target::Player(Q)]);
    assert_eq!(g.state.players[Q.index()].life, 16);
    let a = put(&mut g, P, "Mountain", Zone::Battlefield);
    let b = put(&mut g, P, "Mountain", Zone::Battlefield);
    let wrong = put(&mut g, P, "Hill Giant", Zone::Hand);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: skoa,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let discard = put(&mut g, P, name, Zone::Hand);
    let target = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    announce_activation(&mut g, skoa, 0);
    choose_targets(&mut g, &[Target::Card(target)]);
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut g, Action::BeginOrderedCosts);
    }
    for (kind, cards) in [
        (
            CastCostClause::OriginDiscardNamed {
                name,
                selected: None,
            },
            vec![discard],
        ),
        (CastCostClause::Additional, vec![a, b]),
        (CastCostClause::Mana, vec![]),
    ] {
        let clause = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|c| !c.paid && c.clause == kind)
            .unwrap() as u16;
        apply_raw_and_index(&mut g, Action::ChooseCastCost { clause });
        if cards.is_empty() {
            pay(&mut g);
        }
        for card in cards {
            let object = g.object_ref(card);
            apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        }
    }
    for id in [a, b, discard] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(target));
    assert_eq!(g.object_view(wrong).zone, Zone::Hand);
    resolve(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert!(g.on_battlefield(skoa));
}
