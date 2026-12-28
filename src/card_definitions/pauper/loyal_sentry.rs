pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEntering, Instruction::DestroySource],
    }],
    ..CardRules::EMPTY
};
