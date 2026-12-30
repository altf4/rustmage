pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
