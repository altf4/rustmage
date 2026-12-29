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
            Instruction::counter_unless_pay(CounterSubject::Targets, 4),
            Instruction::Skip(1),
            Instruction::counter_unless_pay(CounterSubject::Targets, 1),
        ],
    ),
    ..CardRules::EMPTY
};
