pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5302),
        2,
    )])],
    ..CardRules::EMPTY
};
