pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::White, ChoiceColor::Black],
                ))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
