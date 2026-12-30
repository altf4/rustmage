pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
