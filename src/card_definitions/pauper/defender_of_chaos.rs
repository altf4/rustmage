pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::PROTECTION_WHITE),
    ..CardRules::EMPTY
};
