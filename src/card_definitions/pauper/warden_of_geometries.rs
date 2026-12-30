pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
