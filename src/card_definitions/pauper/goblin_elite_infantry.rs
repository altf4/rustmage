pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::When {
                event: &TriggerCondition::SelfAttacksOrBlocks,
                guard: StepGuard::Expression {
                    value: StatValue::SourceAttacking,
                    minimum: None,
                    maximum: Some(0),
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, -1, -1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, -1, -1)],
        },
    ],
    ..CardRules::EMPTY
};
