pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5296),
        1,
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
