pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE.union(Keywords::REACH),
    ..CardRules::EMPTY
};
