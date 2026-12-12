pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(3, 1),
    keywords: Keywords::TRAMPLE
        .union(Keywords::LIFELINK)
        .union(Keywords::HASTE),
    ..CardRules::EMPTY
};
