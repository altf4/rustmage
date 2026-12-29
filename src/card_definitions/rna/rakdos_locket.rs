// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::Red; 4]),
                ],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 4]))
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
