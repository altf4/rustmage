const OPTIONAL: TargetSpec = TargetSpec {
    rule: TargetRule::CREATURE,
    min: 0,
    max: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        targets: TargetPlan::Groups(&[OPTIONAL, OPTIONAL]),
        program: &[
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::AttackOrBlock,
                duration: CombatRequirementDuration::ThisCombat,
            },
            Instruction::SelectGroup(1),
            Instruction::ProhibitAttacksThisCombat(Subject::Targets),
            Instruction::ProhibitBlocksThisCombat(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
