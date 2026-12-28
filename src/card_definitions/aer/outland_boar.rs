// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    ..CardRules::EMPTY
};
