pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Forest", "Plains"]),
            ..ActivatedAbility::TAP_WHITE
        },
    ],
    ..CardRules::EMPTY
};
