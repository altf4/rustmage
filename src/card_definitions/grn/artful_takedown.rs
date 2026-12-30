pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Target creature gets -2/-4 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -2, -4)],
        },
        SpellMode {
            text: "Choose both modes.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -2, -4),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
