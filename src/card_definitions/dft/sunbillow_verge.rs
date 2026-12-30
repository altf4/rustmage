// Full pinned Oracle/XMage reviewed; paired DFT scenarios exercise actual land-play, entry and mana outcomes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Mountain", "Plains"]),
            ..ActivatedAbility::TAP_RED
        },
    ],
    ..CardRules::EMPTY
};
