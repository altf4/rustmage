pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::cycling(generic(1))],
    ..CardRules::EMPTY
};
