pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(2)])],
    ..CardRules::EMPTY
};
