pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 1, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
