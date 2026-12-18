pub(in crate::cards) const RULES: CardRules = CardRules {
    // Purphoros's Intervention sets the copiable base power to the chosen X.
    effect: Effect::Creature(0, 1),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    deck_limit: None,
    ..CardRules::EMPTY
};
