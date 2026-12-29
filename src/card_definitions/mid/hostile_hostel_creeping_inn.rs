pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    tap: true,
                    ..ActivationCost::mana(generic(1))
                },
                &[
                    Instruction::put_counters(Subject::Source, CounterKind::Soul, 1),
                    Instruction::IfAmountAtLeast {
                        value: AmountValue::SourceCounterQuantity(CounterKind::Soul),
                        minimum: 3,
                        skip: 3,
                    },
                    Instruction::RemoveAllSourceCounters(CounterKind::Soul),
                    Instruction::TransformSource,
                    Instruction::Untap(Subject::Source),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
