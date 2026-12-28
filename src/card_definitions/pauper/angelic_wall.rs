pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLYING.union(Keywords::DEFENDER),
    ..CardRules::EMPTY
};
