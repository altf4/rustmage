pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
