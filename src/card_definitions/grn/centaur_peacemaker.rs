// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Each,
        AmountValue::Fixed(4),
    )])],
    ..CardRules::EMPTY
};
