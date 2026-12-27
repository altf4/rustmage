pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
