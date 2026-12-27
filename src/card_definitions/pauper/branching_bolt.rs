pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Branching Bolt deals 3 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(3)],
        },
        SpellMode {
            text: "Branching Bolt deals 3 damage to target creature without flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(3)],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::Keyword(Keywords::FLYING),
                }),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
                }),
            ]),
            program: &[
                Instruction::Damage(3),
                Instruction::SelectGroup(1),
                Instruction::Damage(3),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
