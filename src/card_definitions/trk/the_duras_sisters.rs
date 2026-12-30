// Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(6010),
        1,
    )])],
    ..CardRules::EMPTY
};
