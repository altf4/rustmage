pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    extras: &CardExtras {
        toxic: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
