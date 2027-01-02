pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::TAP,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::DestroyManaValueExactly {
                kinds: u16::MAX,
                excluded: LAND_KIND,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Charge),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
