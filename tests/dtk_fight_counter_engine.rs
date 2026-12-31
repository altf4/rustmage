//! Exact fight participants, delayed counter recipients and counter observers.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const WATCH_FIGHTS: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
            program: &[Instruction::may(1), Instruction::FightSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureFights,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::End,
                ability: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutDelayedObjectCounters {
                kind: CounterKind::PlusOne,
                amount: 2,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const OBSERVE_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureCounterPlaced(CounterKind::PlusOne),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
const PLACE_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            2,
        )],
    ),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn settle_fights(game: &mut Game) {
    for _ in 0..48 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            return;
        }
        match game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }));
            }
            ref pending => panic!("fight requires a separate choice: {pending:?}"),
        }
    }
    panic!("fight did not finish");
}

fn enter_end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

fn delayed_subjects(game: &Game) -> Vec<ObjectRef> {
    let mut subjects = game
        .state
        .linked_choices
        .iter()
        .flat_map(|choices| choices.delayed_steps.iter())
        .map(|step| step.item.event_object.as_ref().unwrap().object)
        .collect::<Vec<_>>();
    subjects.sort_unstable_by_key(|object| object.card);
    subjects
}

#[test]
fn distinct_fighters_get_exact_delayed_counters_even_when_the_fight_deals_zero_damage() {
    let watcher = Card::from_name("Hill Giant").unwrap();
    let fight = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCH_FIGHTS), (fight, &FIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let watcher = spawn(&mut game, player, watcher, Zone::Battlefield);
    let first = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let second = put(&mut game, player, "Ruin Crab", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let fight = spawn(&mut game, player, fight, Zone::Hand);
    let exact = [game.object_ref(first), game.object_ref(second)];
    announce(
        &mut game,
        fight,
        &[Target::Card(first), Target::Card(second)],
    );
    settle_fights(&mut game);
    assert_eq!(delayed_subjects(&game), exact);
    assert_eq!(game.object_view(first).damage, 0);
    assert_eq!(game.object_view(second).damage, 0);
    game.move_object(watcher, Zone::Graveyard);
    game.change_controller(exact[0], player.other());
    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    assert_ne!(game.object_ref(second), exact[1]);
    enter_end_step(&mut game);
    settle_fights(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(unrelated, CounterKind::PlusOne), 0);
    assert!(delayed_subjects(&game).is_empty());
}

#[test]
fn self_fight_occurs_once_and_uses_the_following_end_step() {
    let watcher = Card::from_name("Hill Giant").unwrap();
    let fight = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCH_FIGHTS), (fight, &FIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, watcher, Zone::Battlefield);
    let fighter = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let spell = spawn(&mut game, player, fight, Zone::Hand);
    enter_end_step(&mut game);
    announce(
        &mut game,
        spell,
        &[Target::Card(fighter), Target::Card(fighter)],
    );
    settle_fights(&mut game);
    assert_eq!(game.state.step, Step::End);
    assert_eq!(delayed_subjects(&game), [game.object_ref(fighter)]);
    assert_eq!(game.counter_count(fighter, CounterKind::PlusOne), 0);
    passes(&mut game);
    assert_ne!(game.state.active, player);
    enter_end_step(&mut game);
    settle_fights(&mut game);
    assert_eq!(game.counter_count(fighter, CounterKind::PlusOne), 2);
}

#[test]
fn declining_or_losing_the_target_creates_no_fight_receipt() {
    let watcher = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCH_FIGHTS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let entrant = spawn(&mut game, player, watcher, Zone::Hand);
    let fighter = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);
    cast(&mut game, entrant, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(fighter),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let mut stale = game.clone();
    stale.move_object(fighter, Zone::Exile);
    stale.move_object(fighter, Zone::Battlefield);
    settle_fights(&mut stale);
    assert!(delayed_subjects(&stale).is_empty());

    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle_fights(&mut declined);
    assert!(delayed_subjects(&declined).is_empty());
    let accept = Action::ChooseOptional { accept: true };
    check_partial_menu(&game, &accept);
    act(&mut game, accept);
    settle_fights(&mut game);
    assert_eq!(game.object_view(fighter).damage, 4);
    assert_eq!(delayed_subjects(&game), [game.object_ref(entrant)]);
}

#[test]
fn another_creatures_direct_counter_placement_observes_either_placing_player() {
    let watcher = Card::from_name("Hill Giant").unwrap();
    let placement = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(watcher, &OBSERVE_COUNTERS), (placement, &PLACE_COUNTERS)]);
    let controller = Player::P0;
    for caster in [controller, controller.other()] {
        let mut game = scenario(caster);
        let watcher = spawn(&mut game, controller, watcher, Zone::Battlefield);
        let own = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        let away = put(
            &mut game,
            controller.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let spell = spawn(&mut game, caster, placement, Zone::Hand);

        for recipient in [watcher, away] {
            let mut branch = game.clone();
            cast(&mut branch, spell, Some(Target::Card(recipient)));
            settle(&mut branch);
            assert_eq!(branch.counter_count(recipient, CounterKind::PlusOne), 2);
            assert_eq!(
                branch.counter_count(watcher, CounterKind::PlusOne),
                if recipient == watcher { 2 } else { 0 }
            );
        }

        cast(&mut game, spell, Some(Target::Card(own)));
        passes(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].controller, controller);
        assert_eq!(
            game.state.stack[0].event_object.as_ref().unwrap().object,
            game.object_ref(own)
        );
        passes(&mut game);
        act(&mut game, Action::ChooseOptional { accept: true });
        settle(&mut game);
        assert_eq!(game.counter_count(own, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(watcher, CounterKind::PlusOne), 1);
    }
}

#[test]
fn counters_on_entry_trigger_only_the_other_observer_and_its_follow_up_can_be_declined() {
    let watcher = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &OBSERVE_COUNTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = spawn(&mut game, player, watcher, Zone::Hand);
    let second = spawn(&mut game, player, watcher, Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);
    cast(&mut game, second, None);
    passes(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].source.unwrap().object,
        game.object_ref(first)
    );
    assert_eq!(
        game.state.stack[0].event_object.as_ref().unwrap().object,
        game.object_ref(second)
    );
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].source.unwrap().object,
        game.object_ref(second)
    );
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 2);
}
