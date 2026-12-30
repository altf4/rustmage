pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::LoseLife(
        PlayerSet::Each,
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
