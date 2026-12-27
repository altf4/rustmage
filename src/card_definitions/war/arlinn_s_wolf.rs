pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    ..CardRules::EMPTY
};
