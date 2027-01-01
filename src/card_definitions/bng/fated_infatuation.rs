pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::CreateCopyTokenFromTargetWithLki,
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
