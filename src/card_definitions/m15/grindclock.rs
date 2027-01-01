pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )]),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PLAYER),
            &[Instruction::Mill(
                PlayerSet::Targeted,
                MillAmount::Amount(AmountValue::SourceCounterQuantity(CounterKind::Charge)),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
