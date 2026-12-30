pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::If {
                guard: StepGuard::VoidActive,
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::Skip(1),
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
