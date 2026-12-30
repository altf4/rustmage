pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::connive(
        Subject::Source,
        1,
    )])],
    ..CardRules::EMPTY
};
