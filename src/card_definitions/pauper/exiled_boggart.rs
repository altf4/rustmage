pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::discard(1)])],
    ..CardRules::EMPTY
};
