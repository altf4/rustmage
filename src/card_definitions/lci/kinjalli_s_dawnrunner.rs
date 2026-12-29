pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::Explore(
        Subject::Source,
    )])],
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};
