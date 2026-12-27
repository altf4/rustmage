pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH.union(Keywords::WITHER),
    ..CardRules::EMPTY
};
