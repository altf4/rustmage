pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Each,
        3,
    )])],
    ..CardRules::EMPTY
};
