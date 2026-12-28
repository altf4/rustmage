pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
    ..CardRules::EMPTY
};
