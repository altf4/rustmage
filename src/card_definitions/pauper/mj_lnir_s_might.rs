pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::damage(4),
            Instruction::exile_and_play_through_next_turn(1),
        ],
    ),
    ..CardRules::EMPTY
};
