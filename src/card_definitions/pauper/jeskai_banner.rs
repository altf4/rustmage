pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE | colors::RED }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Red],
            ))
            .with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
