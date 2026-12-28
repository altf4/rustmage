pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy target nonbasic land.",
            targets: one(TargetRule::Filtered {
                base: &object(2),
                predicate: &TargetPredicate::Nonbasic,
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(16)),
                TargetSpec::one(TargetRule::Filtered {
                    base: &object(2),
                    predicate: &TargetPredicate::Nonbasic,
                }),
            ]),
            program: &[
                Instruction::Destroy,
                Instruction::SelectGroup(1),
                Instruction::Destroy,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
