pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Target creature you control explores, then it explores again.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::Explore(Subject::Targets),
                Instruction::Explore(Subject::Targets),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
