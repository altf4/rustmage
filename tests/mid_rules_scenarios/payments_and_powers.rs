use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REPEATED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    generic: 2,
                    colored: [0, 0, 1, 0, 0, 0],
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::Valor,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn repeated_mixed_cost_queues_a_single_independent_paid_count() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REPEATED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, id, None);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 5];
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    let parent = g.snapshot();
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 0 });
    assert!(g.state.stack.is_empty());
    g.restore(&parent).unwrap();
    act(&mut g, Action::ChooseX { value: 2 });
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert!(declined.state.stack.is_empty());
    let payment = Action::PayResolutionMana {
        payment: [0, 0, 2, 0, 0, 4],
    };
    let mut indexed = g.clone();
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &payment)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut g, payment);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].x, Some(2));
    assert_eq!(g.counter_count(id, CounterKind::Valor), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(id, CounterKind::Valor), 2);
    indexed.move_object(id, Zone::Exile);
    indexed.move_object(id, Zone::Battlefield);
    assert_eq!(indexed.counter_count(id, CounterKind::Valor), 0);
}

const COVEN: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::DistinctControlledCreaturePowers,
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn coven_counts_effective_powers_at_entry_and_again_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &COVEN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Goblin Piker", Zone::Hand);
    let mut equal = g.clone();
    cast(&mut equal, source, None);
    settle(&mut equal);
    assert_eq!(equal.state.players[p.index()].life, 20);
    g.add_counter(body, CounterKind::PlusOne, 1);
    cast(&mut g, source, None);
    for _ in 0..2 {
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.state.stack.len(), 1);
    let mut departed = g.clone();
    departed.move_object(body, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
}

const PAID_PHASING: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 0, 0, 0],
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1 | 16 | 32,
                    relation: -1,
                    other: true,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::PutCountersScaled {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::PhaseOut(Subject::Targets),
            ],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn paid_reflexive_targets_range_from_zero_to_the_payment_and_survive_source_departure() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PAID_PHASING)]);
    let who = Player::P0;
    let mut g = scenario(who);
    let source = put(&mut g, who, "Hill Giant", Zone::Hand);
    let creature = put(&mut g, who.other(), "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, who, "Candy Trail", Zone::Battlefield);
    let enchantment = put(&mut g, who.other(), "Leyline of Hope", Zone::Battlefield);
    let island = put(&mut g, who, "Island", Zone::Battlefield);
    let select = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    cast(&mut g, source, None);
    g.state.players[who.index()].mana = [0, 1, 0, 0, 0, 2];
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    let payment = Action::PayResolutionMana {
        payment: [0, 2, 0, 0, 0, 2],
    };
    reject(&mut g, payment.clone());
    act(&mut g, Action::TapMana { card: island });
    act(&mut g, payment);
    assert_eq!(g.state.players[who.index()].mana, [0; 6]);
    assert!(g.object_view(island).tapped);
    let snap = g.snapshot();
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    assert!(zero.state.stack.last().unwrap().targets.is_empty());
    settle(&mut zero);
    assert_eq!(zero.counter_count(source, CounterKind::PlusOne), 2);
    let mut one = g.clone();
    act(&mut one, select(enchantment));
    act(&mut one, Action::FinishTargets);
    settle(&mut one);
    assert_eq!(one.object_view(enchantment).zone, Zone::PhasedOut);
    assert_eq!(one.counter_count(source, CounterKind::PlusOne), 2);
    reject(&mut g, select(source));
    reject(&mut g, select(island));
    let mut indexed = g.clone();
    let i = g
        .legal_actions()
        .iter()
        .position(|a| *a == select(creature))
        .unwrap();
    indexed.apply_index(who, indexed.revision(), i).unwrap();
    act(&mut g, select(creature));
    assert_eq!(indexed.snapshot(), g.snapshot());
    reject(&mut g, select(creature));
    act(&mut g, select(artifact));
    reject(&mut g, select(enchantment));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    assert_eq!(g.state.stack.last().unwrap().targets.len(), 2);
    let mut stale = g.clone();
    stale.move_object(creature, Zone::Hand);
    stale.move_object(artifact, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.counter_count(source, CounterKind::PlusOne), 0);
    g.move_object(creature, Zone::Hand);
    g.move_object(creature, Zone::Battlefield);
    g.move_object(source, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(g.object_view(artifact).zone, Zone::PhasedOut);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    g.restore(&snap).unwrap();
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    assert!(g.legal_actions().contains(&select(creature)));
}
