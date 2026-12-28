pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
    ..CardRules::EMPTY
};
