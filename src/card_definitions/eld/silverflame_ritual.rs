pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::White),
                minimum: 3,
                skip: 1,
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
