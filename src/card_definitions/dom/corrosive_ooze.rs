pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByEquippedCreature,
            &[Instruction::ScheduleStepWithEventEquipmentThisTurn {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::DestroyEventEquipment],
        ),
    ],
    ..CardRules::EMPTY
};
