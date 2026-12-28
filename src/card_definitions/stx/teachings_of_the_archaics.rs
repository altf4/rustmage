pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::OpponentHandSizeExcess),
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 1,
                skip: 4,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 4,
                skip: 2,
            },
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
