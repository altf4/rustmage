//! Counter costs, triggered mana and exact source histories.
use crate::{
    activation,
    flows::{advance, attack, cast_x},
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{
    cards::{CounterKind, Counters, Keywords, Mana},
    engine::*,
};

#[test]
fn ral_requires_distinct_permanents_and_can_instead_deal_three_damage() {
    let mut g = scenario(P);
    let ral = put(&mut g, P, "Ral Zarek", Hand);
    let land = put(&mut g, Q, "Forest", Battlefield);
    cast(&mut g, ral, None);
    settle(&mut g);
    assert_eq!(g.counter_count(ral, CounterKind::Loyalty), 4);
    reject(&mut g, activation(ral, 2));
    let mut burn = g.clone();
    branch(&mut burn, activation(ral, 1));
    aim(&mut burn, Target::Player(Q));
    pay_if_pending(&mut burn);
    assert_eq!(burn.counter_count(ral, CounterKind::Loyalty), 2);
    settle(&mut burn);
    assert_eq!(burn.state.players[1].life, 17);
    reject(&mut burn, activation(ral, 0));

    g.state.objects[ral as usize].tapped = true;
    act(&mut g, activation(ral, 0));
    branch(&mut g, target_card(land));
    reject(&mut g, target_card(land));
    branch(&mut g, target_card(ral));
    pay_if_pending(&mut g);
    assert_eq!(g.counter_count(ral, CounterKind::Loyalty), 5);
    let mut stale = g.clone();
    stale.move_object(land, Hand);
    settle(&mut stale);
    assert!(!stale.object_view(ral).tapped);
    settle(&mut g);
    assert!(g.object_view(land).tapped);
    assert!(!g.object_view(ral).tapped);
    reject(&mut g, activation(ral, 1));
}

#[test]
fn ral_flips_five_coins_after_spending_his_last_loyalty() {
    let mut g = scenario(P);
    let ral = put(&mut g, P, "Ral Zarek", Battlefield);
    g.add_counter(ral, CounterKind::Loyalty, 7);
    g.state.rng.0 = 42;
    let mut expected = g.state.rng;
    let heads = (0..5).map(|_| expected.below(2)).sum::<u64>();
    assert_eq!(heads, 2);
    branch(&mut g, activation(ral, 2));
    pay_if_pending(&mut g);
    assert_eq!(g.object_view(ral).zone, Graveyard);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.rng, expected);
    let turns = g.observe(Q).turn_schedule.unwrap().pending;
    assert_eq!(turns.len(), 1);
    assert_eq!((turns[0].player, turns[0].count), (P, heads));
    for active in [P, P, Q] {
        g.state.step = Step::End;
        g.give_priority();
        passes(&mut g);
        assert_eq!(g.state.active, active);
    }
}

#[test]
fn savageborn_hydra_uses_x_for_entry_and_either_hybrid_payment_for_later_counters() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Savageborn Hydra", Hand);
    let mut zero = g.clone();
    cast_x(&mut zero, card, 0, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(card).zone, Graveyard);
    cast_x(&mut g, card, 3, &[]);
    settle(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 3);
    assert!(g.keywords(card).contains(Keywords::DOUBLE_STRIKE));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation(card, 0));
    let mut early = g.clone();
    early.state.players[0].mana = [8; 6];
    early.state.step = Step::Upkeep;
    reject(&mut early, activation(card, 0));
    for (cost, payment, count) in [(0, [0, 0, 0, 1, 0, 1], 4), (1, [0, 0, 0, 0, 1, 1], 5)] {
        g.state.players[0].mana = payment;
        branch(&mut g, activation(card, 0));
        reject(&mut g, Action::ChooseActivationCost { cost: 1 - cost });
        branch(&mut g, Action::ChooseActivationCost { cost });
        branch(&mut g, Action::PayCosts { payment });
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), count);
        assert_eq!(g.state.players[0].mana, [0; 6]);
    }
    assert_eq!(stats(&g, card), (5, 5));
}

#[test]
fn vorel_doubles_every_kind_present_at_resolution_on_either_players_artifact_creature_or_land() {
    let mut g = scenario(P);
    let vorel = put(&mut g, P, "Vorel of the Hull Clade", Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let targets = [
        put(&mut g, Q, "Tormod's Crypt", Battlefield),
        put(&mut g, P, "Bear Cub", Battlefield),
        put(&mut g, Q, "Forest", Battlefield),
    ];
    let payment = [0, 1, 0, 0, 1, 0];
    g.state.players[0].mana = payment;
    branch(&mut g, activation(vorel, 0));
    reject(&mut g, target_card(walker));
    for target in targets {
        let mut play = g.clone();
        play.add_counter(target, CounterKind::Charge, 2);
        branch(&mut play, target_card(target));
        branch(&mut play, Action::PayCosts { payment });
        assert!(play.object_view(vorel).tapped);
        play.add_counter(target, CounterKind::Shield, 1);
        settle(&mut play);
        assert_eq!(play.counter_count(target, CounterKind::Charge), 4);
        assert_eq!(play.counter_count(target, CounterKind::Shield), 2);
    }
}

fn tap_for_mana(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn ancient_adds_the_lands_actual_type_for_either_player_but_never_doubles_druid_mana() {
    let mut g = scenario(P);
    put(&mut g, P, "Zhur-Taa Ancient", Battlefield);
    let druid = put(&mut g, P, "Zhur-Taa Druid", Battlefield);
    let land = put(&mut g, P, "Forest", Battlefield);
    let maze = put(&mut g, Q, "Maze's End", Battlefield);
    for player in &mut g.state.players {
        player.mana = [0; 6];
    }
    branch(&mut g, Action::TapMana { card: land });
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
    branch(&mut g, tap_for_mana(druid, [0, 0, 0, 0, 1, 0]));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 3, 0]);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.players[1].life, 20);
    act(&mut g, Action::Pass);
    branch(&mut g, tap_for_mana(maze, [0, 0, 0, 0, 0, 1]));
    assert_eq!(g.state.players[1].mana, [0, 0, 0, 0, 0, 2]);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
}

#[test]
fn restore_the_peace_returns_combat_and_mana_damage_sources_only_for_the_same_incarnation() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Battlefield);
    let druid = put(&mut g, Q, "Zhur-Taa Druid", Battlefield);
    let quiet = put(&mut g, P, "Hill Giant", Battlefield);
    let spell = put(&mut g, P, "Restore the Peace", Hand);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    act(&mut g, Action::Pass);
    branch(&mut g, tap_for_mana(druid, [0, 0, 0, 0, 1, 0]));
    settle(&mut g);
    assert_eq!(g.state.players.each_ref().map(|p| p.life), [19, 18]);
    g.change_controller(g.object_ref(attacker), Q);
    g.state.players[0].mana = [1, 1, 0, 0, 0, 1];
    cast(&mut g, spell, None);
    let mut fresh = g.clone();
    fresh.move_object(druid, Hand);
    fresh.move_object(druid, Battlefield);
    settle(&mut fresh);
    assert!(fresh.on_battlefield(druid));
    settle(&mut g);
    assert_eq!(g.object_view(attacker).zone, Hand);
    assert_eq!(g.object_view(druid).zone, Hand);
    assert_eq!([g.hand_count(P), g.hand_count(Q)], [1, 1]);
    assert!(g.on_battlefield(quiet));
    assert_eq!(g.state.players.each_ref().map(|p| p.life), [19, 18]);
}
