pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
