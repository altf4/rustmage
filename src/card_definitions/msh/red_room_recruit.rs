pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::connive(
        Subject::Source,
        1,
    )])],
    ..CardRules::EMPTY
};
