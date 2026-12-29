pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::IfBargained { skip: 2 },
            Instruction::Damage(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 2,
            }),
            Instruction::Skip(1),
            Instruction::Damage(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
