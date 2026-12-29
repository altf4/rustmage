pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
