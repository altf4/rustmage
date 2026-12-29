pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksOrBlocks,
            &[Instruction::ScheduleStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::destroy_permanent(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};
