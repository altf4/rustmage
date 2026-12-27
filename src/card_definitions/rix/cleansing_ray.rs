pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a Vampire",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Vampire"),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy an enchantment",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
