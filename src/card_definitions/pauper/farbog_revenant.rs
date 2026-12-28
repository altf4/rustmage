pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::SKULK.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
