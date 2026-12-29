pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5320),
        2,
    )])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
