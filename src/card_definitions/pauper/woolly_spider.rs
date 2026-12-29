pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreatureWithKeyword(Keywords::FLYING),
        &[Instruction::grow(Subject::Source, 0, 2)],
    )],
    ..CardRules::EMPTY
};
