pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    3,
                ),
                skip: 2,
            },
            Instruction::damage(4),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
