pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(4, 1),
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
