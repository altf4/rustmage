pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +1/+1",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::grow(Subject::Targets, 1, 1)],
        },
        SpellMode {
            text: "Target creature gets -1/-1",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::grow(Subject::Targets, -1, -1)],
        },
        SpellMode {
            text: "Target creature gets +1/+1 + Target creature gets -1/-1",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -1, -1),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[generic(0), generic(0), generic(2)]),
    ..CardRules::EMPTY
};
