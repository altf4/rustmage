pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::PutCountersScaled {
                    subject: Subject::Targets,
                    kind: CounterKind::MinusOne,
                    amount: AmountValue::SourceCounterQuantity(CounterKind::MinusOne),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
