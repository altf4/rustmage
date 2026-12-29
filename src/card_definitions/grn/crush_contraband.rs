pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Exile target enchantment",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Choose both modes",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::ENCHANTMENT),
            ]),
            program: &[
                Instruction::EXILE,
                Instruction::SelectGroup(1),
                Instruction::EXILE,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
