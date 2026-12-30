pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    activated: &[ActivatedAbility::cycling(ManaCost::RED)],
    ..CardRules::EMPTY
};
