pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                }),
                minimum: 1,
                skip: 2,
            },
            Instruction::Counter,
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<1>(CounterSubject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
