pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    deck_limit: None,
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
