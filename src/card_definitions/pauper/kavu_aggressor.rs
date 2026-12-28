pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::CANT_BLOCK,
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),
        kicked_entry_counters: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
