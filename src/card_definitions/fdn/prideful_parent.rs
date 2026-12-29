pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5261),
        1,
    )])],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
