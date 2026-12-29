pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::unearth(ManaCost::BLACK)],
    ..CardRules::EMPTY
};
