pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
