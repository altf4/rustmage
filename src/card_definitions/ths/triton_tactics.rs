pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 0, 3),
            Instruction::Untap(Subject::Targets),
            Instruction::ScheduleEndCombatThisTurnWithTargets { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::TapCreaturesBlockedByDelayedObjectsThisTurn],
    )],
    ..CardRules::EMPTY
};
