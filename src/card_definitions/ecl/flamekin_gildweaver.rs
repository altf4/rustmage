pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
