pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
