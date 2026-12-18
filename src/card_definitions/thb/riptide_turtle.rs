pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::FLASH.union(Keywords::DEFENDER),
    ..CardRules::EMPTY
};
