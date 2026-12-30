pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +3/+0",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::grow(Subject::Targets, 3, 0)],
        },
        SpellMode {
            text: "Target creature gets first strike",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        },
        SpellMode {
            text: "Target creature gets +3/+0 + Target creature gets first strike",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::grow(Subject::Targets, 3, 0),
                Instruction::SelectGroup(1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[generic(0), generic(0), generic(3)]),
    ..CardRules::EMPTY
};
