pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::LandsEnteredThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -4, -4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -2, -2),
        ],
    ),
    ..CardRules::EMPTY
};
