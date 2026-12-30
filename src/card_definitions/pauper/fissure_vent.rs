pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target nonbasic land.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Nonbasic,
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::LAND,
                    predicate: &TargetPredicate::Nonbasic,
                }),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
