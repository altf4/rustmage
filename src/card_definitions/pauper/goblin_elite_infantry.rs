pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &TriggeredAbility::blocks_or_becomes_blocked(&[Instruction::grow(
        Subject::Source,
        -1,
        -1,
    )]),
    ..CardRules::EMPTY
};
