// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                ability: 0,
            },
            Instruction::EndTurn,
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::Controller)],
    }],
    ..CardRules::EMPTY
};
