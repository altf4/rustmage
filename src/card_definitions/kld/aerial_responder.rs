pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
