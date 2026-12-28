pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksOrBlocks,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroySource],
        },
    ],
    ..CardRules::EMPTY
};
