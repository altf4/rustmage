pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HEXPROOF,
    activated: &[ActivatedAbility::cycling(ManaCost::BLUE)],
    ..CardRules::EMPTY
};
