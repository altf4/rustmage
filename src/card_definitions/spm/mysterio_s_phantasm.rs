pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::mill(
        PlayerSet::Controller,
        1,
    )])],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
