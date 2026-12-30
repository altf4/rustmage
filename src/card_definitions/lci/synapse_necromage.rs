pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5292),
        2,
    )])],
    ..CardRules::EMPTY
};
