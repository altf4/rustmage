pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player draws two cards.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::Draw(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Target player discards two cards.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::Discard(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
    ]),
    ..CardRules::EMPTY
};
