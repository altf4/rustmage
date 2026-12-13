pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK.union(Keywords::HASTE)),

    ..CardRules::EMPTY
};
