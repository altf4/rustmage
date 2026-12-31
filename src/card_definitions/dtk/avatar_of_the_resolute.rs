pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::OtherControlledCreaturesWithCounter(
                CounterKind::PlusOne,
            )),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
