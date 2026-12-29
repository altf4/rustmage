pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5318),
        1,
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
