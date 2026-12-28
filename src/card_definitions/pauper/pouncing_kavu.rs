pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        kicked_entry_counters: 2,
        kicked_entry_keywords: Keywords::HASTE,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
