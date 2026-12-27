pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
