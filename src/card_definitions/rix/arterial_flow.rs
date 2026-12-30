pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Vampire"]),
                skip: 1,
            },
            Instruction::lose_and_gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
