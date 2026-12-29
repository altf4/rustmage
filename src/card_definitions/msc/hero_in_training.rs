pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::If {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Hero"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
            skip: 1,
        },
        Instruction::gain_life(2),
    ])],
    ..CardRules::EMPTY
};
