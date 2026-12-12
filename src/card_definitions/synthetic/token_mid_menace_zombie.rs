pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 0),
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
