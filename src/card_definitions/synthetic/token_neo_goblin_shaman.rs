pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::create_tokens(
        Card::from_catalogue_id(5302),
        1,
    )])],
    ..CardRules::EMPTY
};
