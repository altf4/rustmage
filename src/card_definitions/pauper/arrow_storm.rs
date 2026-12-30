pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::If {
                guard: StepGuard::Attacked,
                skip: 2,
            },
            Instruction::Damage {
                amount: AmountValue::Fixed(5),
                mode: DamageMode::Unpreventable,
            },
            Instruction::Skip(1),
            Instruction::damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
