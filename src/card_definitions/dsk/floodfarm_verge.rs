pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Island", "Plains"]),
            ..ActivatedAbility::TAP_BLUE
        },
    ],
    ..CardRules::EMPTY
};
