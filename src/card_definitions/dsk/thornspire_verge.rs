pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Forest", "Mountain"]),
            ..ActivatedAbility::TAP_GREEN
        },
    ],
    ..CardRules::EMPTY
};
