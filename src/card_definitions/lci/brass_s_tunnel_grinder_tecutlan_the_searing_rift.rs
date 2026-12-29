pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DiscardThenDraw {
            players: PlayerSet::Controller,
            count: DiscardCount::Any,
            bonus: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::DescendedThisTurn, 1),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::Bore, 1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Bore),
                    minimum: 3,
                    skip: 2,
                },
                Instruction::RemoveAllSourceCounters(CounterKind::Bore),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
