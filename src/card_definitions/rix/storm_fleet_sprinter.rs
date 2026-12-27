// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE.union(Keywords::CANT_BE_BLOCKED),
    ..CardRules::EMPTY
};
