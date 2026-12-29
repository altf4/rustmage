pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksWhileSaddled,
            &[Instruction::ScheduleStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
                ability: 2,
                this_turn_only: true,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ChooseSaddleRiders(
                SaddleRiderEffect::BlinkSourceAndUpToOne,
            )],
        ),
    ],
    activated: &[ActivatedAbility::saddle::<1>()],
    ..CardRules::EMPTY
};
