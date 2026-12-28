pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
