// Direct typed rules from the pinned Oracle and XMage sources.
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: ENERGY,
            amount: AmountValue::Fixed(2),
        }]),
        TriggeredAbility::attacks(&[
            Instruction::MayPayPlayerCounters {
                cost: PlayerCounterCost {
                    kind: ENERGY,
                    amount: 2,
                },
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ]),
    ],
    ..CardRules::EMPTY
};
