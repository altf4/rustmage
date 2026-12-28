pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::If {
                guard: StepGuard::Attacked,
                skip: 2,
            },
            Instruction::DamageUnpreventable(5),
            Instruction::Skip(1),
            Instruction::Damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
