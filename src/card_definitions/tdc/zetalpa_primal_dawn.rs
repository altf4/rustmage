pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 8),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::INDESTRUCTIBLE),
    ..CardRules::EMPTY
};
