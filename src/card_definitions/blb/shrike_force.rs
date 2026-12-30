pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::DOUBLE_STRIKE),
    ..CardRules::EMPTY
};
