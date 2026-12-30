// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[Instruction::connive(
        Subject::Source,
        1,
    )])],
    ..CardRules::EMPTY
};
