pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpentKind(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
