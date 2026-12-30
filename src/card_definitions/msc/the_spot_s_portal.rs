pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::PutTargetsInLibrary(LibraryPosition::Bottom),
            Instruction::If {
                guard: StepGuard::at_most(
                    StatValue::Count(CountFilter {
                        subtype: Some("Villain"),
                        ..CountFilter::controlled(0)
                    }),
                    0,
                ),
                skip: 1,
            },
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
