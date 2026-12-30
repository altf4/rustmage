pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::discard_from(
        PlayerSet::Each,
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
