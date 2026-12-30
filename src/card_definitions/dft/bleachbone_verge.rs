// Full pinned Oracle/XMage reviewed; paired DFT scenarios exercise actual land-play, entry and mana outcomes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Plains", "Swamp"]),
            ..ActivatedAbility::TAP_WHITE
        },
    ],
    ..CardRules::EMPTY
};
