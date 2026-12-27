pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
