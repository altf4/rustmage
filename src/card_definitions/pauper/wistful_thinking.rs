pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
