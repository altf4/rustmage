pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
