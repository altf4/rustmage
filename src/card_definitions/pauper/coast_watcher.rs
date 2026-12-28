pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::PROTECTION_GREEN),
    ..CardRules::EMPTY
};
