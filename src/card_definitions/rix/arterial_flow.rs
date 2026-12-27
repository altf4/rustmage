pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard(PlayerSet::Opponent, 2),
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Vampire"]),
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
