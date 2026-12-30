pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::dies(&[Instruction::LoseLife(
        PlayerSet::Each,
        AmountValue::Fixed(3),
    )])],
    ..CardRules::EMPTY
};
