pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(15992),
        1,
    )])],
    ..CardRules::EMPTY
};
