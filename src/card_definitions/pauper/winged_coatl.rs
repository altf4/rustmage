pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH
        .union(Keywords::FLYING)
        .union(Keywords::FLASH),
    ..CardRules::EMPTY
};
