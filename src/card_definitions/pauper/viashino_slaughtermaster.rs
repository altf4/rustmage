pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Green],
            )),
            &[Instruction::grow(Subject::Source, 1, 1)],
        )
    }],
    ..CardRules::EMPTY
};
