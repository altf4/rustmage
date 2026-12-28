pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerLife,
                    minimum: None,
                    maximum: Some(5),
                },
                skip: 1,
            },
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::INDESTRUCTIBLE),
        ],
    ),
    ..CardRules::EMPTY
};
