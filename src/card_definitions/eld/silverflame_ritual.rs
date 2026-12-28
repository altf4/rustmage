pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::YOURS,
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::White),
                minimum: 3,
                skip: 1,
            },
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
