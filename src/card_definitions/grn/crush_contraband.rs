pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target artifact",
            targets: one(object(16)),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Exile target enchantment",
            targets: one(object(32)),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Choose both modes",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(16)),
                TargetSpec::one(object(32)),
            ]),
            program: &[
                Instruction::Exile,
                Instruction::SelectGroup(1),
                Instruction::Exile,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
