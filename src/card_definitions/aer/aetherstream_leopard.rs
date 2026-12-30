// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(1),
        }]),
        TriggeredAbility::attacks(&[
            Instruction::MayPayPlayerCounters {
                cost: PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 1,
                },
                skip: 1,
            },
            Instruction::grow(Subject::Source, 2, 0),
        ]),
    ],
    ..CardRules::EMPTY
};
