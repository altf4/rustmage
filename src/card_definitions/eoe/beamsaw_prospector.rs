pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(5238),
        1,
    )])],
    ..CardRules::EMPTY
};
