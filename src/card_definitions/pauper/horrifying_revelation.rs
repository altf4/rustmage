pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
