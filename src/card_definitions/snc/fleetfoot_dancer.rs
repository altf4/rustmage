pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE
        .union(Keywords::LIFELINK)
        .union(Keywords::HASTE),
    ..CardRules::EMPTY
};
