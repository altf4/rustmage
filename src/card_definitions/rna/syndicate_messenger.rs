pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5477),
        1,
    )])],

    ..CardRules::EMPTY
};
