pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -1, -1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Faerie"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
