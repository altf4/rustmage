// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    ..CardRules::EMPTY
};
