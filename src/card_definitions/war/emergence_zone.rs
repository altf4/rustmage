const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GrantCastAsThoughFlash {
                kinds: 0,
                duration: CastFlashDuration::UntilCleanup,
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
