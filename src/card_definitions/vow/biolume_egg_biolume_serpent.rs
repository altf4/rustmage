pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    source_only: true,
                    ..SacrificeFilter::ANY
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDepartedSource { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedObjectsTransformed],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(2)],
        },
    ],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
