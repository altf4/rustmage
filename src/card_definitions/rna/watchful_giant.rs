pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5254),
        1,
    )])],

    ..CardRules::EMPTY
};
