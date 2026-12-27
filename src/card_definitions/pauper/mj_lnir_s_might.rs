pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Damage(4),
            Instruction::ExileTopPlay {
                amount: 1,
                next_turn: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
