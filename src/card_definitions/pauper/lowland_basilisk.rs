pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SourceDealtDamageToCreature { any_subtype: &[] },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyEventPermanent],
        },
    ],
    ..CardRules::EMPTY
};
