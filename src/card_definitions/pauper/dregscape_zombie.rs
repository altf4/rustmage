pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 0,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
