pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        kicker_cost: Some(generic(2)),
        kicked_entry_counters: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
