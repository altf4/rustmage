pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5323),
        1,
    )])],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
