pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Equipment"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5241), 1),
        ],
    ),
    ..CardRules::EMPTY
};
