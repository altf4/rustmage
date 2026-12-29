pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::from_catalogue_id(8111),
        1,
    )])],
    ..CardRules::EMPTY
};
