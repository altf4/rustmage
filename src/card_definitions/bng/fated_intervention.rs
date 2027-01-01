pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(19708), 2),
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
