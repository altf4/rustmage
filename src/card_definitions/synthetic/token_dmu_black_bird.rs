pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    ..CardRules::EMPTY
};
