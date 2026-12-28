pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
