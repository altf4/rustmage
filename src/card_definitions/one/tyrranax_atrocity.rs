pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        toxic: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
