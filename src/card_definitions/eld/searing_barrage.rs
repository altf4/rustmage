pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(5),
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
