pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5323),
        1,
    )])],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
