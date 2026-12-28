pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageToEventObjectScaled(AmountValue::Fixed(
                1,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
