pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),

    ..CardRules::EMPTY
};
