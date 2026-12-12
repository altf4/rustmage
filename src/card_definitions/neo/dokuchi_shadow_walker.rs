pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 3,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
