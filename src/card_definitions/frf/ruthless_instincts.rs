pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target nonattacking creature gains reach and deathtouch until end of turn. Untap it.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Nonattacking,
            }),
            program: &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
                },
                Instruction::Untap(Subject::Targets),
            ],
        },
        SpellMode {
            text: "Target attacking creature gets +2/+2 and gains trample until end of turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
