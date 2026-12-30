pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
