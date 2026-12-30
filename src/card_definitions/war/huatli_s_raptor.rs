pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::Proliferate(
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
