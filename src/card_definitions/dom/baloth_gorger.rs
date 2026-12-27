pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        }),
        kicked_entry_counters: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
