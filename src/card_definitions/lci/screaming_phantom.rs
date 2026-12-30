pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::mill(
        PlayerSet::Controller,
        1,
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
