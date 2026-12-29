// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Exile target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::EXILE],
        },
        SpellMode::untargeted("Manifest dread.", &[Instruction::ManifestDread]),
    ]),
    ..CardRules::EMPTY
};
