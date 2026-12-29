pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Desert"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::surveil(1),
        ],
    ),
    ..CardRules::EMPTY
};
