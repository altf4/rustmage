pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::NONE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerTurn,
                    minimum: None,
                    maximum: Some(0),
                },
                event: &TriggerCondition::SelfAttacksOrBlocks,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::Fixed(1),
                power: 1,
                toughness: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::Fixed(1),
                power: 1,
                toughness: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
