pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Block,
                duration: CombatRequirementDuration::ThisTurn,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
