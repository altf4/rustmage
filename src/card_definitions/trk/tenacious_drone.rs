// Oracle and pinned XMage reviewed. The death trigger survives its source leaving.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card(6007),
        1,
    )])],
    ..CardRules::EMPTY
};
