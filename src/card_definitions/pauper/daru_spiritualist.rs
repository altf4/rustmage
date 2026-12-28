pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureSubtypeTargeted("Cleric"),
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 0, 2)],
    }],
    ..CardRules::EMPTY
};
