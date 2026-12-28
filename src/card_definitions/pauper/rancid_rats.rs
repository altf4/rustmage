pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::SKULK.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
