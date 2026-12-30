pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::Explore(
        Subject::Source,
    )])],
    ..CardRules::EMPTY
};
