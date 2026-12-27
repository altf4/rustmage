pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    keywords: Keywords::REACH.union(Keywords::DEFENDER),
    ..CardRules::EMPTY
};
