pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtDamageToCreature { any_subtype: &[] },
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
