pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),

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
                    amount: 1,
                },
                skip: 2,
            },
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ]),
    ],
    ..CardRules::EMPTY
};
