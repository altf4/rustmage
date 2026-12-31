pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                1,
            )],
        ),
        ActivatedAbility::tap(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Storage,
            },
            Instruction::add_mana(
                ManaUnit::Colorless,
                AmountValue::PaidSourceCounterQuantity(CounterKind::Storage),
            ),
        ]),
    ],
    ..CardRules::EMPTY
};
