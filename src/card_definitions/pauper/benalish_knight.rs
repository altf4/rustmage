pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
