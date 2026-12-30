pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage(4), Instruction::gain_life(2)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
