pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Black),
                minimum: 1,
                skip: 3,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 1,
                skip: 2,
            },
            Instruction::SacrificeNonlandsExceptTypeChoices {
                by_controller: true,
            },
            Instruction::Skip(1),
            Instruction::SacrificeNonlandsExceptTypeChoices {
                by_controller: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
