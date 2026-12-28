pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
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
        SpellMode {
            text: "Choose a card from target player's revealed hand to discard.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::RevealHandDiscard { excluded_kinds: 0 }],
        },
    ]),
    ..CardRules::EMPTY
};
