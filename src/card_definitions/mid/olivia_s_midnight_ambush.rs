pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::IsDayNight(DayNight::Night)),
                minimum: 1,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -13, -13),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -2, -2),
        ],
    ),
    ..CardRules::EMPTY
};
