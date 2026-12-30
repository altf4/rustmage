pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Two-Weapon Fighting",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::double_stats(Subject::Targets)],
        },
        SpellMode {
            text: "Archery",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(5)],
        },
    ]),

    ..CardRules::EMPTY
};
