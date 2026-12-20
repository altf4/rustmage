pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Black),
                minimum: 3,
                skip: 1,
            },
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            Instruction::May { skip: 1 },
            Instruction::ChooseGraveyardReturnWithCounter(CounterKind::PlusOne),
        ],
    ),
    ..CardRules::EMPTY
};
