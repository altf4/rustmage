pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        kicked_entry_counters: 2,
        kicked_entry_keywords: Keywords::FIRST_STRIKE,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
