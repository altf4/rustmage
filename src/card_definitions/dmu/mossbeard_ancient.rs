pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(5)])],
    ..CardRules::EMPTY
};
