pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature with power 4 or greater",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Exile an enchantment",
            targets: one(object(32)),
            program: &[Instruction::Exile],
        },
    ]),
    ..CardRules::EMPTY
};
