pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +1/+1 and gains first strike",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        },
        SpellMode {
            text: "Target Pirate gets +1/+1 and gains double strike",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Pirate"),
            }),
            program: &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DOUBLE_STRIKE,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
