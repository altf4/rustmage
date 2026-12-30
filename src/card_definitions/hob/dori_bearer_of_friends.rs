pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
