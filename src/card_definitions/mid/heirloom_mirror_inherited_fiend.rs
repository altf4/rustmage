pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                tap: true,
                life: 1,
                ..ActivationCost::mana(generic(1))
            },
            &[
                Instruction::draw(1),
                Instruction::mill(PlayerSet::Controller, 1),
                Instruction::put_counters(Subject::Source, CounterKind::Ritual, 1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Ritual),
                    minimum: 3,
                    skip: 2,
                },
                Instruction::RemoveAllSourceCounters(CounterKind::Ritual),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
