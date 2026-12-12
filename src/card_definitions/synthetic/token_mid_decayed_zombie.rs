pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DECAYED,
    ..CardRules::EMPTY
};
