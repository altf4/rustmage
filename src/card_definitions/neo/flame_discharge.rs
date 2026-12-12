pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ModifiedCreaturesAtCast,
                minimum: 1,
                skip: 2,
            },
            Instruction::DamageScaled(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(2),
            ])),
            Instruction::Skip(1),
            Instruction::DamageScaled(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        record_modified_creatures_at_cast: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
