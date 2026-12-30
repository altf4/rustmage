pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),

    triggers: &[
        TriggeredAbility::enters(&[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        }]),
        TriggeredAbility::attacks(&[
            Instruction::MayPayPlayerCounters {
                cost: PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 2,
                },
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ]),
    ],
    ..CardRules::EMPTY
};
