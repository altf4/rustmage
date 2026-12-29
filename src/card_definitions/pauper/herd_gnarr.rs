pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 2, 2)],
    }],
    ..CardRules::EMPTY
};
