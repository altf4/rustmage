//! Compose exact entry receipts, private deployment and next-end-step return.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const WARKITE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::CaptureEntryResult,
            Instruction::MayDeployFromHandOrGraveyardAtMost {
                filter: SearchFilter::Creature,
                maximum_mana_value: AmountValue::Fixed(3),
                counters: (CounterKind::PlusOne, 0),
            },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::ScheduleStepWithEntryResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 1,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        ),
    ],
    ..CardRules::EMPTY
};

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn select_in_owned_fork(game: &mut Game, card: CardId) {
    let action = select(game, card);
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut indexed = scenario(P);
    indexed.restore(&before).unwrap();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), before);
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

fn begin_end_step(game: &mut Game, active: Player) {
    game.state.active = active;
    game.state.step = Step::Main2;
    game.give_priority();
    resolve_top(game);
    assert_eq!(game.state.step, Step::End);
}

#[test]
fn mixed_deployment_is_private_and_return_follows_only_the_exact_entrant_after_source_leaves() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &WARKITE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Hand);
    let hand = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let grave = put(&mut game, P, "Centaur Courser", Zone::Graveyard);
    let expensive = put(&mut game, P, "Rumbling Baloth", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let noncreature = put(&mut game, P, "Opt", Zone::Hand);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    let blink = put(&mut game, P, "Essence Flux", Zone::Hand);

    cast(&mut game, source, None);
    resolve_top(&mut game);
    cast(&mut game, bounce, Some(Target::Card(source)));
    resolve_top(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    resolve_top(&mut game);
    assert_eq!(game.actor(), Some(P));
    assert_eq!(
        game.observe(P).effect_choice.unwrap().candidates,
        [game.object_ref(hand), game.object_ref(grave)]
    );
    assert_eq!(
        game.observe(Q).effect_choice.unwrap().candidates,
        [game.object_ref(grave)]
    );
    for card in [expensive, foreign, noncreature, source] {
        let invalid = select(&game, card);
        reject(&mut game, invalid);
    }

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert!(declined.observe(P).delayed_steps.is_none());
    assert_eq!(declined.object_view(hand).zone, Zone::Hand);
    assert_eq!(declined.object_view(grave).zone, Zone::Graveyard);

    let mut from_hand = game.clone();
    select_in_owned_fork(&mut from_hand, hand);
    select_in_owned_fork(&mut game, grave);
    let arrival = game.object_ref(grave);
    for (branch, card) in [(&from_hand, hand), (&game, grave)] {
        assert_eq!(branch.object_view(card).zone, Zone::Battlefield);
        assert!(branch.keywords(card).contains(Keywords::HASTE));
        assert_eq!(branch.counter_count(card, CounterKind::PlusOne), 0);
    }

    game.record_control(arrival, Q, None);
    assert!(game.keywords(grave).contains(Keywords::HASTE));
    begin_end_step(&mut game, Q);
    let delayed = game.state.stack.last().unwrap();
    assert_eq!(delayed.controller, P);
    assert!(delayed.targets.is_empty());
    settle(&mut game);
    assert_eq!(game.object_view(grave).zone, Zone::Hand);
    assert_eq!(game.object_view(grave).owner, P);

    let old = from_hand.object_ref(hand);
    cast(&mut from_hand, blink, Some(Target::Card(hand)));
    settle(&mut from_hand);
    let new = from_hand.object_ref(hand);
    assert_ne!(new, old);
    assert!(!from_hand.keywords(hand).contains(Keywords::HASTE));
    begin_end_step(&mut from_hand, Q);
    settle(&mut from_hand);
    assert_eq!(from_hand.object_ref(hand), new);
    assert_eq!(from_hand.object_view(hand).zone, Zone::Battlefield);
}

#[test]
fn a_late_deployment_waits_for_the_following_end_step_and_countering_return_keeps_haste() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &WARKITE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let blink = put(&mut game, P, "Essence Flux", Zone::Hand);
    let counter = put(&mut game, Q, "Tale's End", Zone::Hand);
    let own_island = put(&mut game, P, "Island", Zone::Battlefield);
    let opposing_islands = [
        put(&mut game, Q, "Island", Zone::Battlefield),
        put(&mut game, Q, "Island", Zone::Battlefield),
    ];
    begin_end_step(&mut game, P);
    act(&mut game, Action::TapMana { card: own_island });
    cast(&mut game, blink, Some(Target::Card(source)));
    resolve_top(&mut game);
    resolve_top(&mut game);
    select_in_owned_fork(&mut game, creature);
    let arrival = game.object_ref(creature);
    assert_eq!(game.state.step, Step::End);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.observe(P).delayed_steps.unwrap().len(), 1);

    resolve_top(&mut game);
    assert_eq!(game.object_ref(creature), arrival);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    begin_end_step(&mut game, Q);
    let delayed = Target::Stack(game.state.stack.last().unwrap().id);
    let mut uncountered = game.clone();
    settle(&mut uncountered);
    assert_eq!(uncountered.object_view(creature).zone, Zone::Hand);

    for card in opposing_islands {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, counter, Some(delayed));
    settle(&mut game);
    assert!(game.observe(P).delayed_steps.is_none());
    assert_eq!(game.object_ref(creature), arrival);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    resolve_top(&mut game);
    assert_eq!(game.object_ref(creature), arrival);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
}

#[test]
fn a_replaced_deployment_gives_no_haste_and_schedules_no_return() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &WARKITE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::HillGiant, Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, Q, "Containment Priest", Zone::Battlefield);
    cast(&mut game, source, None);
    resolve_top(&mut game);
    resolve_top(&mut game);
    select_in_owned_fork(&mut game, creature);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
    assert!(game.observe(P).delayed_steps.is_none());
    begin_end_step(&mut game, P);
    assert!(game.state.stack.is_empty());
}
