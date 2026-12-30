pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(2),
            kind: CounterKind::MinusOne,
        }],
    ),
    ..CardRules::EMPTY
};
