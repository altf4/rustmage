pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(2, 1),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
