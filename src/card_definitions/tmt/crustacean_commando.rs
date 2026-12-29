pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5278),
        1,
    )])],
    ..CardRules::EMPTY
};
