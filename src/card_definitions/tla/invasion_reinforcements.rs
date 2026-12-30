pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5272),
        1,
    )])],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
