pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter::controlled(16)),
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 1,
            },
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
