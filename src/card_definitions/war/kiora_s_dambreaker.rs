pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::Proliferate(
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
