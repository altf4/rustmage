pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::OwnTurn,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::PLAYER),
                &[Instruction::discard_from(
                    PlayerSet::Targeted,
                    AmountValue::Fixed(1),
                )],
            )
        },
        ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::Untap(Subject::Source)]),
    ],
    extras: &CardExtras {
        activation_put_counters: &[(1, CounterKind::MinusOne, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
