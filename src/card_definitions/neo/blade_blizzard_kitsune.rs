pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 3,
        colored: [1, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
