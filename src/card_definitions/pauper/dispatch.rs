pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter::controlled(16)),
                    minimum: Some(3),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::EXILE,
        ],
    ),
    ..CardRules::EMPTY
};
