pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::If {
                guard: StepGuard::VoidActive,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -10, -10),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -2, -2),
        ],
    ),
    ..CardRules::EMPTY
};
