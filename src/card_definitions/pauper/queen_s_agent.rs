pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::enters(&[Instruction::Explore(
        Subject::Source,
    )])],
    ..CardRules::EMPTY
};
