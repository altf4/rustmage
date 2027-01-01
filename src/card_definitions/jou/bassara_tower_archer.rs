pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::REACH.union(Keywords::HEXPROOF),
    ..CardRules::EMPTY
};
