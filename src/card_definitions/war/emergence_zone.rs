const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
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
