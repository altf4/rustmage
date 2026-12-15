pub(in crate::cards) const RULES: CardRules = CardRules {
    // The creating effect sets the copiable base size.
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    deck_limit: None,
    ..CardRules::EMPTY
};
