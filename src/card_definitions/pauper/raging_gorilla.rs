pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &TriggeredAbility::blocks_or_becomes_blocked(&[Instruction::grow(
        Subject::Source,
        2,
        -2,
    )]),
    ..CardRules::EMPTY
};
