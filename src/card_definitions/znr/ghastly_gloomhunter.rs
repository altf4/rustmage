pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
