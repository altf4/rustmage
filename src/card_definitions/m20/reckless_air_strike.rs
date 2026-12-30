pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Reckless Air Strike deals 3 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
