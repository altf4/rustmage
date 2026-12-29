pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow(
        Subject::Source,
        2,
        0,
    )])],
    ..CardRules::EMPTY
};
