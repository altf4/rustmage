pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Blue,
                            ChoiceColor::Blue,
                            ChoiceColor::Blue,
                            ChoiceColor::Black,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Blue,
                            ChoiceColor::Blue,
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Blue,
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                        ],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::Black; 4]),
                ],
                sacrifice: true,
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Blue; 4]))
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
