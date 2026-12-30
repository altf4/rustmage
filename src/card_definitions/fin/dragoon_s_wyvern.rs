pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5328),
        1,
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
