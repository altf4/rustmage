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
        kicker_cost: Some(generic(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
