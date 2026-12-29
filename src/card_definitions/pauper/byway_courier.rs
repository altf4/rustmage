pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5296),
        1,
    )])],
    ..CardRules::EMPTY
};
