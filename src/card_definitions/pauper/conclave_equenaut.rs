pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
