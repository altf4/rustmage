pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
                other: true,
                ..CountFilter::controlled(1)
            })),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
