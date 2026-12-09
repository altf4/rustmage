pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
