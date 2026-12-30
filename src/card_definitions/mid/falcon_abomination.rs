pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(8111),
        1,
    )])],
    ..CardRules::EMPTY
};
