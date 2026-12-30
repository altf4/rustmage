pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
