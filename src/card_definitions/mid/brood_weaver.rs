pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::from_catalogue_id(8115),
        1,
    )])],
    ..CardRules::EMPTY
};
