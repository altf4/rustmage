pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::VIGILANCE.union(Keywords::CANT_BE_BLOCKED),
    ..CardRules::EMPTY
};
