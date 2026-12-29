pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow(
        Subject::Source,
        0,
        2,
    )])],
    ..CardRules::EMPTY
};
