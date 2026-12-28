pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Vampire"]),
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
