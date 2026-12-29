pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
