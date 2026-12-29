pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player discards two cards.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Target player draws two cards and loses 2 life.",
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
