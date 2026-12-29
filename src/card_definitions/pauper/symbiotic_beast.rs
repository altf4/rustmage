pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5249),
        4,
    )])],
    ..CardRules::EMPTY
};
