pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    ..CardRules::EMPTY
};
