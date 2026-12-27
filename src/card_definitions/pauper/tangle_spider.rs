pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
