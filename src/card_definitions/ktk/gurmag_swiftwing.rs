pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::HASTE),
    ..CardRules::EMPTY
};
