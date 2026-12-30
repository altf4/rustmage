pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Destroy all creatures",
            &[Instruction::DestroyKindsRememberControllers(CREATURE_KIND)],
        ),
        SpellMode::untargeted(
            "Destroy all artifacts and enchantments",
            &[Instruction::DestroyKindsRememberControllers(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
