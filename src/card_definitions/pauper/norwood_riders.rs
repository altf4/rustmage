pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MAX_ONE_BLOCKER,
    ..CardRules::EMPTY
};
