pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Island", "Swamp"]),
            ..ActivatedAbility::TAP_BLACK
        },
    ],
    ..CardRules::EMPTY
};
