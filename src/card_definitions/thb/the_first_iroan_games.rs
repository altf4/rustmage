pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5241), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 3,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::ControlledCreaturePowerAtLeast {
                            minimum: 4,
                            other: false,
                        },
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(10352), 1)],
        },
    ],
    ..CardRules::EMPTY
};
