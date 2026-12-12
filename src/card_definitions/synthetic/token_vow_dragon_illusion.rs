pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    deck_limit: None,
    ..CardRules::EMPTY
};
