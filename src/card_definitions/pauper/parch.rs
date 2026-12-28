pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Parch deals 2 damage to any target.",
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
        },
        SpellMode {
            text: "Parch deals 4 damage to target blue creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Colors(2),
            }),
            program: &[Instruction::damage(4)],
        },
    ]),
    ..CardRules::EMPTY
};
