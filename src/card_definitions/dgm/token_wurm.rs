pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
