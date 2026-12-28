pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Parch deals 2 damage to any target.",
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(2)],
        },
        SpellMode {
            text: "Parch deals 4 damage to target blue creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Colors(2),
            }),
            program: &[Instruction::Damage(4)],
        },
    ]),
    ..CardRules::EMPTY
};
