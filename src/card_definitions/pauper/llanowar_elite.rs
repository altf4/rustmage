pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        kicker_cost: Some(generic(8)),
        kicked_entry_counters: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
