pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::White; 4]),
                ],
                sacrifice: true,
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Green; 4]))
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
