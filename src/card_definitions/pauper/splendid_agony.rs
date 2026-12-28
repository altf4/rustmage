pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 1,
            max: 2,
        }),
        &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(2),
            kind: CounterKind::MinusOne,
        }],
    ),
    ..CardRules::EMPTY
};
