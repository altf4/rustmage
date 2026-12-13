pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Two-Weapon Fighting",
            targets: one(TargetRule::Creature),
            program: &[Instruction::DoublePowerAndToughness(Subject::Targets)],
        },
        SpellMode {
            text: "Archery",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(5)],
        },
    ]),

    ..CardRules::EMPTY
};
