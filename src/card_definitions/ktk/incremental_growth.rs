const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Grouped {
    base: &TargetRule::CREATURE,
    constraint: TargetGroupConstraint::DistinctOccurrences,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE; 3]),
        &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::PutCountersOnTargetGroup {
                group: 1,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::PutCountersOnTargetGroup {
                group: 2,
                kind: CounterKind::PlusOne,
                amount: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
