pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
