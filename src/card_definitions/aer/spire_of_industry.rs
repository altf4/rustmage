pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                1,
            ),
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    life: 1,
                    ..ActivationCost::TAP
                },
                &[Instruction::AddMana(ManaProduction::any_color(1))],
            )
        },
    ],
    ..CardRules::EMPTY
};
