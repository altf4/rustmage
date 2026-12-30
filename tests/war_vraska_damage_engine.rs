//! Actual damage triggers retain exact dealers and damaged planeswalkers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};
use std::collections::BTreeMap;

const P: Player = Player::P0;
const Q: Player = Player::P1;
const VRASKA: &str = "Vivien, Arkbow Ranger";
const LEGACY: &str = "Impact Tremors";
const ASSASSIN: &str = "Goblin Piker";

const VRASKA_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::DamageDealer,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
const LEGACY_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::destroy_permanent(Subject::DamageRecipient)],
    }],
    ..CardRules::EMPTY
};
const ASSASSIN_RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::destroy_permanent(Subject::DamageRecipient)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, owner: Player, name: &str, loyalty: u64) -> CardId {
    let id = put(game, owner, name, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, loyalty);
    id
}

fn hit(source: DamageSource, target: Target, amount: i128, combat: bool) -> DamageEvent {
    DamageEvent {
        source,
        target,
        amount,
        combat,
        preventable: true,
    }
}

fn finish(game: &mut Game) {
    game.state_based_actions();
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

#[test]
fn controlled_deathtouch_groups_actual_damage_by_exact_dealer_and_player_or_planeswalker() {
    let _rules = fixture_rules::activate(&[(named(VRASKA), &VRASKA_RULES)]);
    let mut game = scenario(P);
    let observer = walker(&mut game, P, VRASKA, 5);
    let opposing_observer = walker(&mut game, Q, VRASKA, 5);
    let first = put(&mut game, P, "Vampire of the Dire Moon", Zone::Battlefield);
    let second = put(&mut game, P, "Foulmire Knight", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Vampire of the Dire Moon", Zone::Battlefield);
    let plain = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    game.state.objects[land as usize].gained_keywords = Keywords::DEATHTOUCH;
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let a = walker(&mut game, Q, "Ajani, Caller of the Pride", 10);
    let b = walker(&mut game, Q, "Chandra, Awakened Inferno", 10);
    let [
        first_dealer,
        second_dealer,
        enemy_dealer,
        plain_dealer,
        land_dealer,
    ] = [first, second, enemy, plain, land].map(|id| game.damage_source(id));
    let [first_ref, second_ref, a_ref, b_ref] = [first, second, a, b].map(|id| game.object_ref(id));
    game.apply_damage_batch(&[
        hit(first_dealer, Target::Player(Q), 1, false),
        hit(first_dealer, Target::Player(Q), 2, false),
        hit(first_dealer, Target::Card(a), 2, true),
        hit(first_dealer, Target::Card(b), 1, false),
        hit(first_dealer, Target::Card(creature), 1, false),
        hit(second_dealer, Target::Player(Q), 1, true),
        hit(second_dealer, Target::Card(a), 1, false),
        hit(enemy_dealer, Target::Player(P), 1, true),
        hit(plain_dealer, Target::Player(Q), 1, false),
        hit(land_dealer, Target::Player(Q), 1, false),
    ]);
    assert_eq!(game.state.pending_triggers.len(), 6);
    let mut player_hits = BTreeMap::new();
    let mut walker_hits = BTreeMap::new();
    let mut opposing = 0;
    for packet in &game.state.pending_triggers {
        let source = packet.source.unwrap();
        assert!(packet.targets.is_empty());
        let dealer = packet.event_object.as_ref().unwrap().object;
        if source.id == opposing_observer {
            assert_eq!(packet.controller, Q);
            assert_eq!(dealer, enemy_dealer.reference);
            opposing += 1;
            continue;
        }
        assert_eq!(source.id, observer);
        assert_eq!(packet.controller, P);
        if let Some(event) = packet.damage_event {
            assert_eq!(event.dealer, Some(dealer));
            assert!(
                player_hits
                    .insert((dealer, event.player), event.amount)
                    .is_none()
            );
        } else {
            let event = packet.damage_received.as_ref().unwrap();
            assert!(
                walker_hits
                    .insert((dealer, event.recipient), event.amount)
                    .is_none()
            );
        }
    }
    assert_eq!(opposing, 1);
    assert_eq!(
        player_hits,
        BTreeMap::from([((first_ref, Q), 3), ((second_ref, Q), 1)])
    );
    assert_eq!(
        walker_hits,
        BTreeMap::from([
            ((first_ref, a_ref), 2),
            ((first_ref, b_ref), 1),
            ((second_ref, a_ref), 1)
        ])
    );

    let mut reentered = game.clone();
    reentered.move_object(first, Zone::Exile);
    reentered.move_object(first, Zone::Battlefield);
    assert_ne!(reentered.object_ref(first), first_ref);
    finish(&mut reentered);
    assert_eq!(reentered.counter_count(first, CounterKind::PlusOne), 0);
    assert_eq!(reentered.counter_count(second, CounterKind::PlusOne), 2);

    game.change_controller(first_ref, Q);
    finish(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(plain, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(land, CounterKind::PlusOne), 0);
}

#[test]
fn assassin_observes_combat_and_noncombat_damage_before_loyalty_results_with_exact_victims() {
    let _rules = fixture_rules::activate(&[(named(ASSASSIN), &ASSASSIN_RULES)]);
    let mut game = scenario(P);
    let source = put(&mut game, P, ASSASSIN, Zone::Battlefield);
    let a = walker(&mut game, Q, "Ajani, Caller of the Pride", 10);
    let b = walker(&mut game, Q, "Chandra, Awakened Inferno", 10);
    let protected = walker(&mut game, Q, "Mordenkainen", 10);
    game.state.objects[a as usize].gained_keywords = Keywords::HEXPROOF;
    game.state.objects[protected as usize].gained_keywords =
        Keywords::protection_from_color(ChoiceColor::Red);
    let [a_ref, b_ref] = [a, b].map(|id| game.object_ref(id));
    let dealer = game.damage_source(source);
    game.apply_damage_batch(&[
        hit(dealer, Target::Card(a), 1, false),
        hit(dealer, Target::Card(a), 2, false),
        hit(dealer, Target::Card(b), 1, true),
        hit(dealer, Target::Card(protected), 1, false),
        hit(dealer, Target::Player(Q), 1, false),
    ]);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.pending_triggers.len(), 2);
    let hits: BTreeMap<_, _> = game
        .state
        .pending_triggers
        .iter()
        .map(|packet| {
            assert_eq!(packet.source.unwrap().object, dealer.reference);
            assert!(packet.targets.is_empty());
            let receipt = packet.damage_received.as_ref().unwrap();
            (receipt.recipient, receipt.amount)
        })
        .collect();
    assert_eq!(hits, BTreeMap::from([(a_ref, 3), (b_ref, 1)]));
    assert_eq!(game.counter_count(a, CounterKind::Loyalty), 7);
    assert_eq!(game.counter_count(b, CounterKind::Loyalty), 9);
    assert_eq!(game.counter_count(protected, CounterKind::Loyalty), 10);

    let mut both = game.clone();
    finish(&mut both);
    assert_eq!(both.object_view(a).zone, Zone::Graveyard);
    assert_eq!(both.object_view(b).zone, Zone::Graveyard);
    game.move_object(source, Zone::Exile);
    game.move_object(b, Zone::Exile);
    game.move_object(b, Zone::Battlefield);
    game.add_counter(b, CounterKind::Loyalty, 10);
    assert_ne!(game.object_ref(b), b_ref);
    finish(&mut game);
    assert_eq!(game.object_view(a).zone, Zone::Graveyard);
    assert_eq!(game.object_view(b).zone, Zone::Battlefield);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
}

#[test]
fn planeswalker_only_deathtouch_keeps_last_known_dealers_and_ignores_player_and_prevented_damage() {
    let _rules = fixture_rules::activate(&[
        (named(LEGACY), &LEGACY_RULES),
        (named(VRASKA), &VRASKA_RULES),
    ]);
    let mut game = scenario(P);
    let observer = put(&mut game, P, LEGACY, Zone::Battlefield);
    let vraska = walker(&mut game, P, VRASKA, 5);
    let dealer = put(&mut game, P, "Vampire of the Dire Moon", Zone::Battlefield);
    let recipient = walker(&mut game, Q, "Ajani, Caller of the Pride", 10);
    let protected = walker(&mut game, Q, "Chandra, Awakened Inferno", 10);
    game.state.objects[protected as usize].gained_keywords =
        Keywords::protection_from_color(ChoiceColor::Black);
    let source = game.damage_source(dealer);
    game.move_object(dealer, Zone::Graveyard);
    game.apply_damage_batch(&[
        hit(source, Target::Player(Q), 1, false),
        hit(source, Target::Card(recipient), 1, false),
        hit(source, Target::Card(protected), 1, false),
    ]);
    assert!(!game.advance_replacements(false));
    let legacy = game
        .state
        .pending_triggers
        .iter()
        .filter(|packet| packet.source.unwrap().id == observer)
        .collect::<Vec<_>>();
    assert_eq!(legacy.len(), 1);
    assert_eq!(
        legacy[0].damage_received.as_ref().unwrap().recipient,
        game.object_ref(recipient)
    );
    let modern = game
        .state
        .pending_triggers
        .iter()
        .filter(|packet| packet.source.unwrap().id == vraska)
        .collect::<Vec<_>>();
    assert_eq!(modern.len(), 2);
    assert!(
        modern
            .iter()
            .all(|packet| packet.event_object.as_ref().unwrap().object == source.reference)
    );
    finish(&mut game);
    assert_eq!(game.object_view(recipient).zone, Zone::Graveyard);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(protected, CounterKind::Loyalty), 10);
    assert_eq!(game.counter_count(dealer, CounterKind::PlusOne), 0);
}
