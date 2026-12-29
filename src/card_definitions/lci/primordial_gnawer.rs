// Direct typed behavior from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::Discover(
        AmountValue::Fixed(3),
    )])],
    ..CardRules::EMPTY
};
