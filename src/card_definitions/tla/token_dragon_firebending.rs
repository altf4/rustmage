pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddCombatRed(
        AmountValue::Fixed(4),
    )])],
    deck_limit: None,
    ..CardRules::EMPTY
};
