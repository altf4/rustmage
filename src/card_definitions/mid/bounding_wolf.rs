pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH.union(Keywords::REACH),
    ..CardRules::EMPTY
};
