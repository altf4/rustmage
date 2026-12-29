pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        2,
    )])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
