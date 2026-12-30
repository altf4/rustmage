pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledSnow(0)),
                minimum: 3,
                skip: 2,
            },
            Instruction::damage(3),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
