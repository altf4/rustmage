pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::IfTargetLegendary { group: 0, skip: 2 },
            Instruction::SelectGroup(0),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
