pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::attacks(&[Instruction::connive(
        Subject::Source,
        1,
    )])],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
