pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::TAP_ANY_COLOR_FOR_CREATURE_SPELL],
    ..CardRules::EMPTY
};
