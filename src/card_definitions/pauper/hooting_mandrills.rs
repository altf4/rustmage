pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
