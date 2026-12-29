pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage a creature or planeswalker",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Destroy an artifact or enchantment",
            targets: one(object(16 | 32)),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
