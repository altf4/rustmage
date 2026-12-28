pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByArtifactCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 3, 3)],
    }],
    ..CardRules::EMPTY
};
