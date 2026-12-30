pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::FLYING,
                )),
                minimum: 1,
                skip: 2,
            },
            Instruction::counter_unless_pay::<4>(CounterSubject::Targets),
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<1>(CounterSubject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
