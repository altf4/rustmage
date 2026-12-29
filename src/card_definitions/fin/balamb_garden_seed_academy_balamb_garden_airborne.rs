pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    5,
                    &[ChoiceColor::Blue, ChoiceColor::Green],
                ))
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        activation_other_subtype_discounts: &[(1, "Town")],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
