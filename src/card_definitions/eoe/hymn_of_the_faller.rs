pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::surveil(1),
            Instruction::draw(1),
            Instruction::lose_life(1),
            Instruction::If {
                guard: StepGuard::VoidActive,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
