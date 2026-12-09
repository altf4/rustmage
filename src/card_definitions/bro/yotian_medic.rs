pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::LIFELINK,

    ..CardRules::EMPTY
};
