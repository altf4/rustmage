const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Grouped {
    base: &TargetRule::CREATURE,
    constraint: TargetGroupConstraint::DistinctOccurrences,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE; 3]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::SelectGroup(2),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
        ],
    ),
    ..CardRules::EMPTY
};
