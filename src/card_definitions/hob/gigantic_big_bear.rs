pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 7),
    keywords: Keywords::HASTE.union(Keywords::HEXPROOF),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
