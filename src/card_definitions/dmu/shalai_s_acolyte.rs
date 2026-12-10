pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 1,
        }),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
