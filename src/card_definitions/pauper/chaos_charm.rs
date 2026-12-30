pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Wall.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Wall"),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Chaos Charm deals 1 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(1)],
        },
        SpellMode {
            text: "Target creature gains haste until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
