pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            }],
        ),
        ActivatedAbility {
            guard: ActivationGuard::THRESHOLD,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::Any),
                &[Instruction::PreventNextDamageToTarget {
                    amount: AmountValue::Fixed(4),
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
