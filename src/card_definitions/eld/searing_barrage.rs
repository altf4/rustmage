pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(5),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 3,
                skip: 1,
            },
            Instruction::DamageTargetController(3),
        ],
    ),
    ..CardRules::EMPTY
};
