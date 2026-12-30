pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::dies(&[Instruction::mill(
        PlayerSet::Each,
        3,
    )])],
    ..CardRules::EMPTY
};
