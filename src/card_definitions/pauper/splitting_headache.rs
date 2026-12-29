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
            text: "Choose a card from target player's revealed hand to discard.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::RevealHandDiscard { excluded_kinds: 0 }],
        },
    ]),
    ..CardRules::EMPTY
};
