pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::gain_life(10),
            Instruction::Skip(1),
            Instruction::gain_life(5),
        ],
    ),
    ..CardRules::EMPTY
};
