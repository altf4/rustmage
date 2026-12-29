pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5298),
        1,
    )])],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
