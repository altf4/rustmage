pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::If {
                guard: StepGuard::Attacked,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
