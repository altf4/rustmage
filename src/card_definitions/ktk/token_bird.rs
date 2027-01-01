pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    deck_limit: None,
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
