pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[Instruction::discard_from(
        PlayerSet::Opponent,
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
