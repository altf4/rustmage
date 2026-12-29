pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::LIFELINK,
    deck_limit: None,
    ..CardRules::EMPTY
};
