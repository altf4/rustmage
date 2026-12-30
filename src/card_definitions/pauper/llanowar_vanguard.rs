pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::grow(
        Subject::Source,
        0,
        4,
    )])],
    ..CardRules::EMPTY
};
