// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::SosPestToken,
        2,
    )])],
    ..CardRules::EMPTY
};
