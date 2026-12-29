const CONTROLLED_GATES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Gate"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::NamedStat {
                kind: CounterKind::PlusOne,
                value: CONTROLLED_GATES,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
