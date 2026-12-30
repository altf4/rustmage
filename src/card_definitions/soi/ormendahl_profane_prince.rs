pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 7),
    keywords: Keywords::FLYING
        .union(Keywords::LIFELINK)
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::HASTE),
    ..CardRules::EMPTY
};
