pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 3, TargetRule::Any),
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
