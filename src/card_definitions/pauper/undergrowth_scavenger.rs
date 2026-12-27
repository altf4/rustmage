pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Graveyard,
                relation: -1,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: true,
            })),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
