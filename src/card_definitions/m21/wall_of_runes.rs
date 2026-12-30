pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
