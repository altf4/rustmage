pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::GrantCastAsThoughFlash {
                kinds: 0,
                duration: CastFlashDuration::UntilCleanup,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
