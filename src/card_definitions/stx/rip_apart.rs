pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage a creature or planeswalker",
            targets: one(object(1 | 64)),
            program: &[Instruction::Damage(3)],
        },
        SpellMode {
            text: "Destroy an artifact or enchantment",
            targets: one(object(16 | 32)),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
