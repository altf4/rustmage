pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        2,
    )])],
    ..CardRules::EMPTY
};
