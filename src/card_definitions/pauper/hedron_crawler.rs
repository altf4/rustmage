pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
