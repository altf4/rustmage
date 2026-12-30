pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
