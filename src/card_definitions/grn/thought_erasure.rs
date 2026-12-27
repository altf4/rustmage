pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::RevealHandDiscard { excluded_kinds: 2 },
            Instruction::Surveil(1),
        ],
    ),
    ..CardRules::EMPTY
};
