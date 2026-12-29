pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::dies(&[Instruction::LoseLife(
        PlayerSet::Each,
        AmountValue::Fixed(4),
    )])],
    ..CardRules::EMPTY
};
