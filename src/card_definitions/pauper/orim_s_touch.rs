pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(4),
            },
            Instruction::Skip(1),
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
