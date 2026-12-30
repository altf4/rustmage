pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
                minimum: 3,
                skip: 1,
            },
            Instruction::scry(3),
        ],
    ),
    ..CardRules::EMPTY
};
