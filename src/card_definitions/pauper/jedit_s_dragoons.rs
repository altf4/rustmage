pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(4)])],
    ..CardRules::EMPTY
};
