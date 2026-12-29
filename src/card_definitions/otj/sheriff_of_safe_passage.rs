pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_counter_rules: &[
            EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::Fixed(1),
            },
            EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::controlled(CREATURE_KIND)
                })),
            },
        ],
        plot_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
