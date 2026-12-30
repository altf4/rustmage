pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(2)])],
    ..CardRules::EMPTY
};
