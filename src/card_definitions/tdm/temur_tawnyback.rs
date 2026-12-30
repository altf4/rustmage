pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::discard(1),
    ])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Green],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
