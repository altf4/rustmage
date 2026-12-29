pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerHandSize,
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -13, -13),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -3, -3),
        ],
    ),
    ..CardRules::EMPTY
};
