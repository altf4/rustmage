pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Red],
                ))
            },
            &[Instruction::surveil(1)],
        ),
    ],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
