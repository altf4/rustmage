pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::If {
                guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(16)), 1),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
