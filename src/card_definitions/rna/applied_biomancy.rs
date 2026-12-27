pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +1/+1",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
            }],
        },
        SpellMode {
            text: "Return target creature to its owner's hand",
            targets: one(TargetRule::Creature),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Choose both modes",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Creature),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::GrowTargetGroup {
                    group: 0,
                    power: 1,
                    toughness: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
