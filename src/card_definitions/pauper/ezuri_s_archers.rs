pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksCreatureWithKeyword(Keywords::FLYING),
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 3, 0)],
    }],
    ..CardRules::EMPTY
};
