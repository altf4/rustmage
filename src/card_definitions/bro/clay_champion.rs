pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(2, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Divided {
                value: &AmountValue::ManaSpentOfColor(ChoiceColor::White),
                divisor: printed_nonzero!(2),
            },
        }],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::PerColorPair {
                color: ChoiceColor::Green,
                counters: 3,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
