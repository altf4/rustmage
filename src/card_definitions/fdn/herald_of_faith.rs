pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::gain_life(2)])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
