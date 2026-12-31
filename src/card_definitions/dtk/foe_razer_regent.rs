pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::may(1), Instruction::FightSource],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureFights,
            &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::End,
                ability: 2,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::PutDelayedObjectCounters {
                kind: CounterKind::PlusOne,
                amount: 2,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
