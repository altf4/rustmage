// Complete typed Oracle behavior from the full pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH
        .union(Keywords::FLYING)
        .union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Divided {
                        value: &AmountValue::ChosenX,
                        divisor: printed_nonzero!(2),
                    },
                ),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::LibrarySearched {
                relation: CastRelation::Opponent,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::draw(1),
            ],
        },
    ],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
