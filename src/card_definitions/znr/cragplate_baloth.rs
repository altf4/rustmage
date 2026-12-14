pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::HEXPROOF.union(Keywords::HASTE),
    extras: &CardExtras {
        uncounterable: true,
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
        }),
        kicked_entry_counters: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
