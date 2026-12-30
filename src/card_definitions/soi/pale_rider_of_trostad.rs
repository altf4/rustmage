pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::SKULK,
    triggers: &[TriggeredAbility::enters(&[Instruction::discard(1)])],
    ..CardRules::EMPTY
};
