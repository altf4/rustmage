pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 7),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow(
        Subject::Source,
        9999,
        0,
    )])],
    ..CardRules::EMPTY
};
