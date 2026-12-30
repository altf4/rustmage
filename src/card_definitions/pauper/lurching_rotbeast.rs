pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility::cycling(ManaCost::BLACK)],
    ..CardRules::EMPTY
};
