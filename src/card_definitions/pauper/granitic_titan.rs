pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
