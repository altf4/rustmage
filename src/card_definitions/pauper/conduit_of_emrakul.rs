pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::ScheduleStepThisTurn {
            step: TriggerStep::MainPhases,
            relation: CastRelation::You,
            ability: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::AddMana(ManaProduction::colorless(2))],
        ),
    ],
    ..CardRules::EMPTY
};
