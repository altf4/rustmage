pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::CONTROLLER_LANDS, 5),
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(generic(1))
                },
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
