pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    ..CardRules::EMPTY
};
