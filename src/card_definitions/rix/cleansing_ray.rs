pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a Vampire",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Vampire"),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy an enchantment",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
