pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::If {
                guard: StepGuard::at_most(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    0,
                ),
                skip: 1,
            },
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
