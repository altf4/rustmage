pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
