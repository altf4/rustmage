pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
