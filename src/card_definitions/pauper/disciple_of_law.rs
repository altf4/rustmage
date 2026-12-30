pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::PROTECTION_RED,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
