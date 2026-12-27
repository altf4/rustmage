pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
