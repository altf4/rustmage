pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(8),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Attack,
                duration: CombatRequirementDuration::ThisTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
