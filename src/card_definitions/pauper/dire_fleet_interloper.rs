pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[Instruction::Explore(
        Subject::Source,
    )])],
    ..CardRules::EMPTY
};
