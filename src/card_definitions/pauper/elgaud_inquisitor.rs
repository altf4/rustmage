pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5342),
        1,
    )])],
    ..CardRules::EMPTY
};
