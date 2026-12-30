pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::mill(
        PlayerSet::Controller,
        4,
    )])],
    ..CardRules::EMPTY
};
