pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
                Instruction::CastHandFreeAtManaValue {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                    filter: CastFilter::InstantSorcery,
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Charge,
                },
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Controller,
                    operation: LibraryArrangement::Scry,
                    amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Charge),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
