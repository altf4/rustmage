pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        entry_processor: Some(EntryProcessorSpec {
            amount: 2,
            kind: CounterKind::PlusOne,
            counters: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
