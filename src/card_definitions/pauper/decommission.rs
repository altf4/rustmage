pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(48)),
        &[
            Instruction::Destroy,
            Instruction::If {
                guard: StepGuard::PermanentLeftBattlefieldThisTurn,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
