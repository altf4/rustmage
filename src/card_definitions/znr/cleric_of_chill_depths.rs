pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventNextControllerUntap(Subject::Entering)],
    }],
    ..CardRules::EMPTY
};
