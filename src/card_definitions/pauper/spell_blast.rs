pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::Spell,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
