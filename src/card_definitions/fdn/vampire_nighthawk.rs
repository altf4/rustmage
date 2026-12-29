pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING
        .union(Keywords::LIFELINK)
        .union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
