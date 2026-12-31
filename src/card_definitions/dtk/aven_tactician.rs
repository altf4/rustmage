pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::Bolster(
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
