// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::LoseLife(
        PlayerSet::Opponent,
        AmountValue::Fixed(2),
    )])],
    ..CardRules::EMPTY
};
