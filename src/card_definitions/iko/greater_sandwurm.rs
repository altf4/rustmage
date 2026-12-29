pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
