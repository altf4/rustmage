pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(65)),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GraveyardCardTypes,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::Damage(6),
            Instruction::Skip(1),
            Instruction::Damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
