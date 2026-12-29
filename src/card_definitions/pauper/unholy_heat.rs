pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GraveyardCardTypes,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::damage(6),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
