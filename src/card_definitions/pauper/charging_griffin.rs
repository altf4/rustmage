pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow(
        Subject::Source,
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
