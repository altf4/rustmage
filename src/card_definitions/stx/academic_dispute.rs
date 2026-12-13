pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Block,
                duration: CombatRequirementDuration::ThisTurn,
            },
            Instruction::May { skip: 1 },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH,
            },
            Instruction::Learn,
        ],
    ),
    ..CardRules::EMPTY
};
