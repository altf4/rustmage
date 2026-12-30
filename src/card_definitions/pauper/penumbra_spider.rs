pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(15998),
        1,
    )])],
    ..CardRules::EMPTY
};
