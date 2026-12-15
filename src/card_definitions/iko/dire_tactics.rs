pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ExileRememberToughness,
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Human"]),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
