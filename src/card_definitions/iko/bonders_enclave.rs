pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(3)),
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
