pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreatureWithKeyword(Keywords::FLYING),
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    ..CardRules::EMPTY
};
