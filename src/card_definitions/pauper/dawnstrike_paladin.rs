pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::LIFELINK.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
