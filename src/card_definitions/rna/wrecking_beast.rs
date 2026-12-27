pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::RIOT.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
