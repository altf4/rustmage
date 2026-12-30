pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature with power 4 or greater",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Exile an enchantment",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::EXILE],
        },
    ]),
    ..CardRules::EMPTY
};
