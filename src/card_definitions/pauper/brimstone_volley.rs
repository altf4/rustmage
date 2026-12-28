pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::Damage(5),
            Instruction::Skip(1),
            Instruction::Damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
