pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::TAP_TWO_COLORLESS],
    ..CardRules::EMPTY
};
