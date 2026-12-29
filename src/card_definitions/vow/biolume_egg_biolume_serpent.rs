pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter::SOURCE,
            },
            &[Instruction::ScheduleNextEndStepWithDepartedSource { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedObjectsTransformed],
        ),
        TriggeredAbility::enters(&[Instruction::scry(2)]),
    ],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
