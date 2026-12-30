pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 3,
                skip: 2,
            },
            Instruction::damage(4),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
