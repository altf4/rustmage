pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage a flyer",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(5)],
        },
        SpellMode {
            text: "Destroy an artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
