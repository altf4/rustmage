pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::enters(&[Instruction::grow(
        Subject::Source,
        2,
        2,
    )])],
    ..CardRules::EMPTY
};
