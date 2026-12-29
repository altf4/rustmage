pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(5)])],
    ..CardRules::EMPTY
};
