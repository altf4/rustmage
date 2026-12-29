pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::DistinctControlledCreaturePowers,
                    minimum: Some(3),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
