pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MIN_THREE_BLOCKERS,
    ..CardRules::EMPTY
};
