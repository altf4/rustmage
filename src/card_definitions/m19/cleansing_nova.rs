pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy all creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(CREATURE_KIND)],
        },
        SpellMode {
            text: "Destroy all artifacts and enchantments",
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
