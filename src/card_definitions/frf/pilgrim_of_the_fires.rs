pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
