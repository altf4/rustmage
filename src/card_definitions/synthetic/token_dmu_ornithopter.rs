pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
