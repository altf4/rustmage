pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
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
            Instruction::grow(Subject::Source, 2, 2),
        ]),
    ],
    ..CardRules::EMPTY
};
