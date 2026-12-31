pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 1)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
        }],
    }],
    ..CardRules::EMPTY
};
