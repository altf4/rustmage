pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Each player draws X cards.",
            &[Instruction::Draw(PlayerSet::Each, AmountValue::ChosenX)],
        ),
        SpellMode::untargeted(
            "Each player mills X cards.",
            &[Instruction::Mill(
                PlayerSet::Each,
                MillAmount::Amount(AmountValue::ChosenX),
            )],
        ),
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
