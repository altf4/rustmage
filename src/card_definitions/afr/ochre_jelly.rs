pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDiesWithCounterAtLeast {
                kind: CounterKind::PlusOne,
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleDeathCopyWithCountersAtNextEnd {
                ability: 1,
                kind: CounterKind::PlusOne,
                divisor: printed_nonzero!(2),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCreatureFromDeathEvent(
                &CopyExceptions::NONE,
            )],
        },
    ],
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
