const CONTROLLED_GATES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Gate"),
    other: false,
    basic: false,
    cards_only: false,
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
