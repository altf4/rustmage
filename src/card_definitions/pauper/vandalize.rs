pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(object(16)),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target land.",
            targets: one(object(2)),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[TargetSpec::one(object(16)), TargetSpec::one(object(2))]),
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
