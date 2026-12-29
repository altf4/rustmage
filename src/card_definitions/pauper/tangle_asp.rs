pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
            &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::destroy_permanent(Subject::Event)],
        ),
    ],
    ..CardRules::EMPTY
};
