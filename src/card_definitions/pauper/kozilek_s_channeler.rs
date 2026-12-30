pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::TAP_TWO_COLORLESS],
    ..CardRules::EMPTY
};
