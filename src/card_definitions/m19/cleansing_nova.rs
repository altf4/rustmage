pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy all creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(1)],
        },
        SpellMode {
            text: "Destroy all artifacts and enchantments",
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(16 | 32)],
        },
    ]),
    ..CardRules::EMPTY
};
