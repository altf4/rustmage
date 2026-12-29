pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
                ))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
