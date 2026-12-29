pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(5, TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::DamageDivided {
                total: AmountValue::Fixed(5),
                remember_creatures: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::White),
                minimum: 1,
                skip: 3,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
                minimum: 1,
                skip: 2,
            },
            Instruction::PreventTargetAttackAndBlockUntilNextTurn,
            Instruction::PreventTargetActivationsUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
