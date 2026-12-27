pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::DEFENDER.union(Keywords::PROTECTION_BLACK),
    ..CardRules::EMPTY
};
