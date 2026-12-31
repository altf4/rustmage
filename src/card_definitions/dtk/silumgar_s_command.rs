pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target noncreature spell. Return target permanent to its owner's hand.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Spell {
                    kinds: 0,
                    excluded: CREATURE_KIND,
                    controller: CastRelation::Any,
                }),
                TargetSpec::one(TargetRule::PERMANENT),
            ]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode {
            text: "Counter target noncreature spell. Target creature gets -3/-3 until end of turn.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Spell {
                    kinds: 0,
                    excluded: CREATURE_KIND,
                    controller: CastRelation::Any,
                }),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -3, -3),
            ],
        },
        SpellMode {
            text: "Counter target noncreature spell. Destroy target planeswalker.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Spell {
                    kinds: 0,
                    excluded: CREATURE_KIND,
                    controller: CastRelation::Any,
                }),
                TargetSpec::one(TargetRule::PLANESWALKER),
            ]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Return target permanent to its owner's hand. Target creature gets -3/-3 until end of turn.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PERMANENT),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -3, -3),
            ],
        },
        SpellMode {
            text: "Return target permanent to its owner's hand. Destroy target planeswalker.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PERMANENT),
                TargetSpec::one(TargetRule::PLANESWALKER),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Target creature gets -3/-3 until end of turn. Destroy target planeswalker.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::PLANESWALKER),
            ]),
            program: &[
                Instruction::grow(Subject::Targets, -3, -3),
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
