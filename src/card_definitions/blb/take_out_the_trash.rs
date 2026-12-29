pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::damage(3),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Raccoon"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 2,
            },
            Instruction::may_discard(1, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
