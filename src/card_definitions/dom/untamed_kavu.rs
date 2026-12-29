pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_entry_counters: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
