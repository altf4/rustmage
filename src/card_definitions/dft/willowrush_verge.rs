// Full pinned Oracle/XMage reviewed; paired DFT scenarios exercise actual land-play, entry and mana outcomes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Forest", "Island"]),
            ..ActivatedAbility::TAP_GREEN
        },
    ],
    ..CardRules::EMPTY
};
