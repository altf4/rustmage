pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(8, 8),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
