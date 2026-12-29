// Full pinned Oracle/XMage reviewed; paired DFT scenarios exercise actual land-play, entry and mana outcomes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Forest", "Swamp"]),
            ..ActivatedAbility::TAP_BLACK
        },
    ],
    ..CardRules::EMPTY
};
