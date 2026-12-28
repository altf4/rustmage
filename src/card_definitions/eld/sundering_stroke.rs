pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 1,
            max: 3,
        }),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 7,
                skip: 2,
            },
            Instruction::DamageAllTargetsScaled(AmountValue::Fixed(7)),
            Instruction::Skip(1),
            Instruction::DamageDivided {
                total: AmountValue::Fixed(7),
                remember_creatures: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
