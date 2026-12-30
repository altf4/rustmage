pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Attack,
                duration: CombatRequirementDuration::ThisTurn,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
