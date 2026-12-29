pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5254), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::create_tokens(Card(5246), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::Sum(&[
                    StatValue::Fixed(1),
                    StatValue::Count(CountFilter {
                        subtype: Some("Food"),
                        ..CountFilter::controlled(0)
                    }),
                ])),
            }],
        },
    ],
    ..CardRules::EMPTY
};
