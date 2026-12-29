pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::MinusOne,
                    amount: AmountValue::SourceCounterQuantity(CounterKind::MinusOne),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
