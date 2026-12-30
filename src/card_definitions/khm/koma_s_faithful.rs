pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::dies(&[Instruction::mill(
        PlayerSet::Each,
        3,
    )])],
    ..CardRules::EMPTY
};
