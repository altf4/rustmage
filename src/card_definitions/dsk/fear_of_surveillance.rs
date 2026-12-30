pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::surveil(1)])],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
