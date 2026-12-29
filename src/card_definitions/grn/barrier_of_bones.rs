pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    ..CardRules::EMPTY
};
