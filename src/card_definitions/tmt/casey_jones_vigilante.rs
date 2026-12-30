// Complete typed source; its independent upkeep delay survives source departure.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(3),
            Instruction::ScheduleStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                ability: 1,
                this_turn_only: false,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::DiscardRandom(PlayerSet::Controller, 3)],
        ),
    ],
    ..CardRules::EMPTY
};
