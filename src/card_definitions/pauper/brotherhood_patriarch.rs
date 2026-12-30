pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::lose_and_gain_life(
        2,
    )])],
    ..CardRules::EMPTY
};
