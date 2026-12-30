pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(15991),
        1,
    )])],
    ..CardRules::EMPTY
};
