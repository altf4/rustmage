pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBlocksOrBecomesBlockedByEquippedCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStepWithEventEquipmentThisTurn {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyEventEquipment],
        },
    ],
    ..CardRules::EMPTY
};
