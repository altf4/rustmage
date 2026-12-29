pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5241), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                3,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::ControlledCreaturePowerAtLeast {
                            minimum: 4,
                            other: false,
                        },
                        1,
                    ),
                    skip: 1,
                },
                Instruction::draw(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::create_tokens(Card(10352), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
