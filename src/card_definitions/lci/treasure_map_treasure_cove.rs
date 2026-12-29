pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::scry(1),
            Instruction::put_counters(Subject::Source, CounterKind::Landmark, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Landmark),
                minimum: 3,
                skip: 3,
            },
            Instruction::RemoveAllSourceCounters(CounterKind::Landmark),
            Instruction::TransformSource,
            Instruction::create_tokens(Card(5302), 3),
        ],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
