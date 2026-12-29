pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::Block,
            duration: CombatRequirementDuration::ThisTurn,
        }],
    ),
    ..CardRules::EMPTY
};
