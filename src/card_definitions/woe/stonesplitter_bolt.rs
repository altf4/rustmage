pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfBargained { skip: 2 },
            Instruction::damage_amount(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 2,
            }),
            Instruction::Skip(1),
            Instruction::damage_amount(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
