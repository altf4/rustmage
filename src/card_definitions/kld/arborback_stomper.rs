pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(5)])],
    ..CardRules::EMPTY
};
