pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 1, 0, 0, 0, 0],
        }),
        kicked_entry_counters: 2,
        kicked_entry_keywords: Keywords::FLYING,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
