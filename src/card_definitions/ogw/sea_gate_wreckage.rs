pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::HandSizeEither(0, 0),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 0, 1],
                }),
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
