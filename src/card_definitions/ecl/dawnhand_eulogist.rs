// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 3),
        Instruction::If {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Elf"),
                    ..CountFilter::in_your_graveyard(0)
                }),
                1,
            ),
            skip: 1,
        },
        Instruction::lose_and_gain_life(2),
    ])],
    ..CardRules::EMPTY
};
