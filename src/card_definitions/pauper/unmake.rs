pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::EXILE]),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
