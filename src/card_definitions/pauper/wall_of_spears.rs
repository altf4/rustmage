pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEFENDER),
    ..CardRules::EMPTY
};
