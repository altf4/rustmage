pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::Explore(
        Subject::Source,
    )])],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
