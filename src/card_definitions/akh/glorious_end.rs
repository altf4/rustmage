// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                ability: 0,
                this_turn_only: false,
            },
            Instruction::EndTurn,
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::LoseGame(PlayerSet::Controller)],
    )],
    ..CardRules::EMPTY
};
