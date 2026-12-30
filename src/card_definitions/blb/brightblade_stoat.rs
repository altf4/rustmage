pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
