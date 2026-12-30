pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
