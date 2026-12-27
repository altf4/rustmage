pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Consuming Bonfire deals 4 damage to target non-Elemental creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutSubtype("Elemental"),
            }),
            program: &[Instruction::Damage(4)],
        },
        SpellMode {
            text: "Consuming Bonfire deals 7 damage to target Treefolk creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Treefolk"),
            }),
            program: &[Instruction::Damage(7)],
        },
    ]),
    ..CardRules::EMPTY
};
