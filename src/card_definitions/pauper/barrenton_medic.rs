pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
        ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::Untap(Subject::Source)]),
    ],
    extras: &CardExtras {
        activation_put_counters: &[(1, CounterKind::MinusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
