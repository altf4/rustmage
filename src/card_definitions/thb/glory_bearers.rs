pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 0, 1)],
    }],
    ..CardRules::EMPTY
};
