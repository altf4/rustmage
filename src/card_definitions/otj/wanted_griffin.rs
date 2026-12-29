pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5612),
        1,
    )])],
    ..CardRules::EMPTY
};
