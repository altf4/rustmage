pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
