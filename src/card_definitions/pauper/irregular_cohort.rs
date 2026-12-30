pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CHANGELING,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(15993),
        1,
    )])],
    ..CardRules::EMPTY
};
