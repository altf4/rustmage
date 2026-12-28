pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeBecomesBlocked("Rat"),
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 2, 0)],
    }],
    ..CardRules::EMPTY
};
