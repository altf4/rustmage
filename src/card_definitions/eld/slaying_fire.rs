pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 3,
                skip: 2,
            },
            Instruction::Damage(4),
            Instruction::Skip(1),
            Instruction::Damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
