pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
