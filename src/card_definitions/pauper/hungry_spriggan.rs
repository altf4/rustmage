pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow(
        Subject::Source,
        3,
        3,
    )])],
    ..CardRules::EMPTY
};
