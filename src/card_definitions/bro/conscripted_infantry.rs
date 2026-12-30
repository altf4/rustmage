pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::from_catalogue_id(6973),
        1,
    )])],
    ..CardRules::EMPTY
};
