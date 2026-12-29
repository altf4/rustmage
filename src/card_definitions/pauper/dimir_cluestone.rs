pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                ))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
