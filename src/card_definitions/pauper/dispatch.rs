pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    3,
                ),
                skip: 1,
            },
            Instruction::EXILE,
        ],
    ),
    ..CardRules::EMPTY
};
