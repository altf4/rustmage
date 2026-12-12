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
