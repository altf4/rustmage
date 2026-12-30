pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
