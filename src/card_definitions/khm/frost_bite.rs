pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(65)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledSnow(0)),
                minimum: 3,
                skip: 2,
            },
            Instruction::Damage(3),
            Instruction::Skip(1),
            Instruction::Damage(2),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
