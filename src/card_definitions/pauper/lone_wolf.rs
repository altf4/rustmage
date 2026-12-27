pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::ASSIGN_AS_UNBLOCKED,
    ..CardRules::EMPTY
};
