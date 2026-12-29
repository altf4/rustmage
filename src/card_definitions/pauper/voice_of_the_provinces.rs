pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5254),
        1,
    )])],
    ..CardRules::EMPTY
};
