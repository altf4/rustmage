pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            min_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Green],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
