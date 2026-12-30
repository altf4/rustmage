pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::HASTE),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
