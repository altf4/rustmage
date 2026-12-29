pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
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
            &[Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Battlefield,
                position: LibraryPosition::TOP,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
