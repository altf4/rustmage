pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
