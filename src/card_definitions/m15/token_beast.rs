pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
