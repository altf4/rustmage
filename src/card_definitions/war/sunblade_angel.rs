pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
