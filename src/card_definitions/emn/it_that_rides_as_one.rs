// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
