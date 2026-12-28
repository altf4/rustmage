//! Committed loyalty counter changes, before the affected permanents leave as SBAs.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SOURCE: &str = "Chandra, Awakened Inferno";
const SECOND: &str = "Chandra, Flame's Fury";
const THIRD: &str = "Ajani, Strength of the Pride";
const RESPONSE: Action = Action::ChooseTarget {
    target: Target::Player(Q),
};
const WALKER_TARGET: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    relation: -1,
    kinds: PLANESWALKER_KIND as u8,
    nonland: false,
    other: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const fn loyalty(amount: i32) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: true,
        once_per_turn: false,
    }
}

const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[loyalty(-7), loyalty(1)],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RETALIATOR: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLoyaltyCountersRemoved,
        targets: one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: true,
            },
            WALKER_TARGET,
        ])),
        program: &[Instruction::DamageScaled(AmountValue::CounterRemovalAmount)],
    }],
    ..WALKER
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LoyaltyPlacedOnControlledPlaneswalkers,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::CounterPlacementAmount,
        }],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ControlledPlaneswalkerLoyalty,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const COENTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                relation: 0,
                other: false,
                kinds: 1 | PLANESWALKER_KIND as u8,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 3,
            max: 3,
        }),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    ),
    ..CardRules::EMPTY
};

const GROW: CardRules = CardRules {
    effect: Effect::Spell(
        one(WALKER_TARGET),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::Loyalty,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};

const CLEAR: CardRules = CardRules {
    effect: Effect::Spell(one(WALKER_TARGET), &[Instruction::RemoveAllCounters]),
    ..CardRules::EMPTY
};

const TWO_HITS: CardRules = CardRules {
    effect: Effect::Spell(
        one(WALKER_TARGET),
        &[Instruction::Damage(2), Instruction::Damage(2)],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, controller: Player, name: &str, loyalty: u64) -> CardId {
    let source = put(game, controller, name, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, loyalty);
    source
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_response_in_fork(game: &mut Game) {
    assert_eq!(game.actor(), Some(P));
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == RESPONSE)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(game, RESPONSE);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, RESPONSE);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn simultaneous_combat_damage_removes_only_available_loyalty_in_one_trigger() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &RETALIATOR)]);
    let mut game = scenario(Q);
    let source = walker(&mut game, P, SOURCE, 4);
    let source_ref = game.object_ref(source);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [giant, bear] {
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card,
                defender: source_ref,
            },
        );
    }
    act(&mut game, Action::FinishAttackers);
    for _ in 0..12 {
        let actions = game.legal_actions();
        if actions.contains(&RESPONSE) {
            break;
        }
        if actions.contains(&Action::FinishBlockers) {
            act(&mut game, Action::FinishBlockers);
        } else {
            act(&mut game, Action::Pass);
        }
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    choose_response_in_fork(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().object, source_ref);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
}

#[test]
fn loyalty_payment_can_trigger_before_sba_but_departure_clears_counters_silently() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &RETALIATOR)]);
    let mut game = scenario(P);
    let source = walker(&mut game, P, SOURCE, 7);
    let mut departed = game.clone();
    departed.move_object(source, Zone::Exile);
    assert!(departed.state.pending_triggers.is_empty());

    activate(&mut game, source, 0);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    choose_response_in_fork(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 13);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);

    let mut prevented = scenario(Q);
    let shielded = walker(&mut prevented, P, SOURCE, 7);
    prevented.add_counter(shielded, CounterKind::Shield, 1);
    let spell = put(&mut prevented, Q, "Shock", Zone::Hand);
    cast(&mut prevented, spell, Some(Target::Card(shielded)));
    settle(&mut prevented);
    assert_eq!(prevented.counter_count(shielded, CounterKind::Shield), 0);
    assert_eq!(prevented.counter_count(shielded, CounterKind::Loyalty), 7);
    assert_eq!(prevented.state.players[Q.index()].life, 20);
}

#[test]
fn remove_all_and_sequential_damage_report_their_separate_committed_removals() {
    for (rules, starting, triggers, life) in [(&CLEAR, 3, 1, 17), (&TWO_HITS, 5, 2, 16)] {
        let _rules = fixture_rules::activate(&[(named(SOURCE), &RETALIATOR), (Card::Shock, rules)]);
        let mut game = scenario(Q);
        let source = walker(&mut game, P, SOURCE, starting);
        let spell = put(&mut game, Q, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(source)));
        pass_pair(&mut game);
        for _ in 0..triggers {
            if let Some(order) = game
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::PutTrigger { .. }))
            {
                act(&mut game, order);
            }
            act(&mut game, RESPONSE);
        }
        assert_eq!(game.state.stack.len(), triggers);
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, life);
    }
}

#[test]
fn a_coentering_observer_counts_existing_loyalty_and_observes_the_new_batch_once() {
    let _rules = fixture_rules::activate(&[
        (named(SOURCE), &WALKER),
        (named(SECOND), &WALKER),
        (named(THIRD), &WALKER),
        (Card::GrizzlyBears, &OBSERVER),
        (Card::Shock, &COENTER),
    ]);
    let mut game = scenario(P);
    walker(&mut game, P, SOURCE, 3);
    walker(&mut game, Q, SOURCE, 6);
    let observer = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut game, P, SECOND, Zone::Graveyard);
    let third = put(&mut game, P, THIRD, Zone::Graveyard);
    let spell = put(&mut game, P, "Shock", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[
            Target::Card(observer),
            Target::Card(second),
            Target::Card(third),
        ],
    );
    pass_pair(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(second, CounterKind::Loyalty), 4);
    assert_eq!(game.counter_count(third, CounterKind::Loyalty), 4);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 11);
}

#[test]
fn the_observer_reads_opposing_placement_after_replacement_and_positive_loyalty_costs() {
    let _rules = fixture_rules::activate(&[
        (named(SOURCE), &WALKER),
        (Card::GrizzlyBears, &OBSERVER),
        (Card::Shock, &GROW),
    ]);
    let mut game = scenario(Q);
    let source = walker(&mut game, P, SOURCE, 1);
    let observer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, Q, "Shock", Zone::Hand);
    put(&mut game, P, "Doubling Season", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(source)));
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
    settle(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 8);

    let mut game = scenario(P);
    let source = walker(&mut game, P, SOURCE, 1);
    let observer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Doubling Season", Zone::Battlefield);
    activate(&mut game, source, 1);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 2);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 2);
}
