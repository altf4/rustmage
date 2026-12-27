pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Tap],
        },
        SpellMode {
            text: "Target creature gets -2/-4 until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: -4,
            }],
        },
        SpellMode {
            text: "Choose both modes.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Creature),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::Tap,
                Instruction::SelectGroup(1),
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: -2,
                    toughness: -4,
                },
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
