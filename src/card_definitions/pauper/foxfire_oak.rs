pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Red, ChoiceColor::Red, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Red, ChoiceColor::Green, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(0, &[ChoiceColor::Green; 3]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 3]))
        },
        &[Instruction::grow(Subject::Source, 3, 0)],
    )],
    ..CardRules::EMPTY
};
