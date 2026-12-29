pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::ControlSubtypeAny(&["Dragon"]),
        ..ActivatedAbility::TAP_ANY_COLOR
    }],
    ..CardRules::EMPTY
};
