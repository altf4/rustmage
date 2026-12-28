// Direct typed rules from the pinned Oracle and XMage sources.
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: ENERGY,
                amount: AmountValue::Fixed(2),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: ENERGY,
                        amount: 2,
                    },
                    skip: 1,
                },
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
