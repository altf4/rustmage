pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),
        kicked_entry_counters: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
