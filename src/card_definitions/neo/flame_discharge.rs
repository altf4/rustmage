pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ModifiedCreaturesAtCast,
                minimum: 1,
                skip: 2,
            },
            Instruction::damage_amount(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(2),
            ])),
            Instruction::Skip(1),
            Instruction::damage_amount(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        record_modified_creatures_at_cast: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
