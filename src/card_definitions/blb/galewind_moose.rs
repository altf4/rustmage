pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::FLASH)
        .union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
