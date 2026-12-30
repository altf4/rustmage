pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5266),
        1,
    )])],
    ..CardRules::EMPTY
};
