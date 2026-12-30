pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: TargetPlan::up_to(1, TargetRule::DEFENDING_CREATURE),
            program: &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::BlockSource,
                duration: CombatRequirementDuration::ThisCombat,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::EACH_END_STEP,
            &[Instruction::SacrificeSource],
        ),
    ],
    ..CardRules::EMPTY
};
