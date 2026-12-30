pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::HEXPROOF,
    triggers: &[TriggeredAbility::attacks(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
