pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::BlockSource,
            duration: CombatRequirementDuration::ThisCombat,
        }],
    }],
    ..CardRules::EMPTY
};
