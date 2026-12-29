pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        4,
    )])],
    ..CardRules::EMPTY
};
