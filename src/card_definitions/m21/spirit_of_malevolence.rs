pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::lose_and_gain_life(
        1,
    )])],
    ..CardRules::EMPTY
};
