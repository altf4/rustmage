pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            &[Instruction::surveil(1)],
        ),
    ],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
