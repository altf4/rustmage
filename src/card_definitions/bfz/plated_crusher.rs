pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE.union(Keywords::HEXPROOF),
    ..CardRules::EMPTY
};
