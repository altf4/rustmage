pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Mountain", "Swamp"]),
            ..ActivatedAbility::TAP_RED
        },
    ],
    ..CardRules::EMPTY
};
